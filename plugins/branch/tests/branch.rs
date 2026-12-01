use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, FolderName, LoadedPlugin, Question, Recorded, TemporaryFolder,
};

const PACKAGE: &str = "blossom-branch";
const LARGE_FILE_SIZE: u64 = 1024 * 1024 + 1;

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(name);
        fs::create_dir_all(folder.path().join("home")).unwrap();
        fs::write(folder.path().join("secret.txt"), "ref: refs/heads/secret").unwrap();
        Self { folder }
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join("home")
    }

    fn repository(&self) -> PathBuf {
        self.path().join("repository")
    }

    fn chosen(self) -> Self {
        fs::create_dir_all(self.repository()).unwrap();
        self
    }

    fn with_head(self, head: &[u8]) -> Self {
        let git = self.repository().join(".git");
        fs::create_dir_all(&git).unwrap();
        fs::write(git.join("HEAD"), head).unwrap();
        self
    }

    fn secret(&self) -> PathBuf {
        self.folder.path().join("secret.txt")
    }
}

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_to_read_one_folder_and_only_contributes_an_indicator() {
    let home = Home::new("branch-describe");
    let branch = loaded(&home.path());
    let description = branch.description();

    assert_eq!(description.display_name, "Branch");
    assert_eq!(description.asks, Access::default());
    assert_eq!(
        description
            .folders
            .iter()
            .map(|folder| folder.name.0.as_str())
            .collect::<Vec<_>>(),
        ["repository"]
    );
    assert!(description.contributions.has_indicator);
    assert!(!description.contributions.has_panel);
    assert!(description.contributions.commands.is_empty());
}

#[test]
fn without_its_folder_it_reads_nothing_and_says_so() {
    let home = Home::new("branch-refused")
        .chosen()
        .with_head(b"ref: refs/heads/main\n");

    assert_eq!(
        value(&home.path(), &Access::default()),
        "Choose a repository"
    );
}

#[test]
fn it_names_the_branch_or_the_commit_of_the_repository() {
    let main = Home::new("branch-main")
        .chosen()
        .with_head(b"ref: refs/heads/main\n");
    let nested = Home::new("branch-nested")
        .chosen()
        .with_head(b"ref: refs/heads/feature/plugins\n");
    let detached = Home::new("branch-detached")
        .chosen()
        .with_head(b"1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b\n");

    assert_eq!(value(&main.path(), &granted()), "main");
    assert_eq!(value(&nested.path(), &granted()), "feature/plugins");
    assert_eq!(value(&detached.path(), &granted()), "Detached at 1a2b3c4");
}

#[test]
fn a_folder_that_is_not_a_repository_or_a_linked_worktree_is_said_as_such() {
    let missing = Home::new("branch-missing");
    let empty = Home::new("branch-empty").chosen();
    let worktree = Home::new("branch-worktree").chosen();
    fs::write(
        worktree.repository().join(".git"),
        "gitdir: /elsewhere/.git/worktrees/plugins\n",
    )
    .unwrap();

    assert_eq!(value(&missing.path(), &granted()), "No repository");
    assert_eq!(value(&empty.path(), &granted()), "No repository");
    assert_eq!(
        value(&worktree.path(), &granted()),
        "Linked worktree or submodule"
    );
}

#[test]
fn a_hostile_head_is_never_shown_as_it_is_and_never_leads_outside() {
    let reordering = Home::new("branch-reordering")
        .chosen()
        .with_head("ref: refs/heads/fix/\u{202e}txt.exe\u{7}\u{200b}\n".as_bytes());
    let marked = Home::new("branch-marked")
        .chosen()
        .with_head("ref: refs/heads/\u{05b0}x-\u{2713}\u{093e}-a\u{0345}\u{0345}\u{0345}\u{0345}\u{0345}-\u{0e31}\n".as_bytes());
    let foreign = Home::new("branch-foreign")
        .chosen()
        .with_head("ref: refs/heads/rama-añadida\n".as_bytes());
    let long = Home::new("branch-long")
        .chosen()
        .with_head(format!("ref: refs/heads/{}\n", "a".repeat(200)).as_bytes());
    let binary = Home::new("branch-binary")
        .chosen()
        .with_head(&[0xff, 0xfe, 0x00]);
    let garbage = Home::new("branch-garbage")
        .chosen()
        .with_head(b"not a head");
    let large = Home::new("branch-large").chosen().with_head(b"");
    File::create(large.repository().join(".git/HEAD"))
        .unwrap()
        .set_len(LARGE_FILE_SIZE)
        .unwrap();
    let linked = Home::new("branch-linked").chosen();
    fs::create_dir_all(linked.repository().join(".git")).unwrap();
    symlink(linked.secret(), linked.repository().join(".git/HEAD")).unwrap();

    assert_eq!(value(&reordering.path(), &granted()), "fix/ txt.exe");
    assert_eq!(value(&marked.path(), &granted()), "x- -a -");
    assert_eq!(value(&foreign.path(), &granted()), "rama-a adida");
    assert_eq!(value(&long.path(), &granted()), "a".repeat(32));
    for unreadable in [&binary, &garbage, &large] {
        assert_eq!(value(&unreadable.path(), &granted()), "Unreadable");
    }
    assert_eq!(value(&linked.path(), &granted()), "No repository");
}

fn loaded(home: &Path) -> LoadedPlugin {
    LoadedPlugin::start(PACKAGE, home, Arc::new(Recorded::new([])))
}

fn value(home: &Path, access: &Access) -> String {
    match loaded(home).ask(Question::Indicator, access) {
        Ok(Answer::Indicator(Some(indicator))) => {
            assert_eq!(indicator.label, "Branch");
            indicator.value
        }
        other => panic!("the indicator was not answered: {other:?}"),
    }
}

fn granted() -> Access {
    Access {
        folders: BTreeMap::from([(
            FolderName("repository".to_owned()),
            "~/repository".to_owned(),
        )]),
        ..Access::default()
    }
}
