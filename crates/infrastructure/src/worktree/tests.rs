use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use blossom_application::acting::Folder;
use blossom_application::worktree::{
    FolderInspection, GitFault, Keeping, MadeWorktree, WorktreeCheck, WorktreeFailure,
    WorktreeName, WorktreeOrder, WorktreeReport, WorktreeTask,
};
use blossom_domain::time::EpochMilliseconds;

use super::{READING, checking, inspection, making, perform, removal};
use crate::git::{Git, PROGRAMS, Ran};
use crate::temporary::TemporaryFolder;

struct Scene {
    folder: TemporaryFolder,
    home: PathBuf,
    git: Git,
    repository: PathBuf,
}

fn installed_programs() -> Vec<PathBuf> {
    PROGRAMS
        .iter()
        .chain(["/usr/bin/git"].iter())
        .map(PathBuf::from)
        .collect()
}

impl Scene {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(&format!("worktree-{name}"));
        let root = fs::canonicalize(&folder.0).unwrap();
        let home = root.join("home");
        let repository = root.join("code").join("blossom");
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join(".gitconfig"), "[user]\n\tuseConfigOnly = true\n").unwrap();
        fs::create_dir_all(repository.join("apps").join("web")).unwrap();
        let git = Git::among(&installed_programs(), &home).expect("git is installed");
        let scene = Self {
            folder,
            home,
            git,
            repository,
        };
        scene.run(
            &scene.repository,
            &["init", "--quiet", "--initial-branch=main"],
        );
        scene.write("README.md", "Blossom\n");
        scene.write(".gitignore", ".env\nnode_modules/\n");
        scene.write("apps/web/index.ts", "export {};\n");
        scene.commit("Start");
        scene
    }

    fn attempt(&self, folder: &Path, texts: &[&str]) -> Ran {
        let mut every = vec![
            "-c",
            "user.name=Blossom",
            "-c",
            "user.email=blossom@example.com",
        ];
        every.extend(texts);
        self.git
            .run(folder, &arguments(&every), READING)
            .unwrap_or_else(|fault| panic!("{texts:?}: {fault:?}"))
    }

    fn run(&self, folder: &Path, texts: &[&str]) -> String {
        let ran = self.attempt(folder, texts);
        assert!(ran.is_success, "{texts:?}: {}", ran.said());
        String::from_utf8(ran.output).unwrap().trim().to_owned()
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.repository.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn commit(&self, message: &str) {
        self.commit_in(&self.repository, message);
    }

    fn commit_in(&self, folder: &Path, message: &str) {
        self.run(folder, &["add", "--all"]);
        self.run(
            folder,
            &["commit", "--quiet", "--allow-empty", "--message", message],
        );
    }

    fn head(&self, folder: &Path) -> String {
        self.run(folder, &["rev-parse", "HEAD"])
    }

    fn repository_folder(&self) -> Folder {
        folder(&self.repository)
    }

    fn order(&self, name: &str, is_typed: bool) -> WorktreeOrder {
        WorktreeOrder {
            folder: self.repository_folder(),
            repository: self.repository_folder(),
            commit: self.head(&self.repository),
            name: WorktreeName::of(name).unwrap(),
            is_typed,
        }
    }

    fn make(&self, name: &str) -> MadeWorktree {
        making::make(&self.git, &self.order(name, true), EpochMilliseconds(0)).unwrap()
    }

    fn has_branch(&self, branch: &str) -> bool {
        self.git
            .run(
                &self.repository,
                &arguments(&[
                    "show-ref",
                    "--verify",
                    "--quiet",
                    &format!("refs/heads/{branch}"),
                ]),
                READING,
            )
            .unwrap()
            .is_success
    }

    fn inspect(&self, folder: &Path) -> FolderInspection {
        inspection::inspect(&self.git, folder, &self.home)
    }

    fn check(&self, made: &MadeWorktree) -> Option<WorktreeCheck> {
        checking::check(&self.git, made)
    }

    fn witness(&self, name: &str) -> (PathBuf, PathBuf) {
        let witness = self.folder.0.join(format!("{name}-ran"));
        let script = self.folder.0.join(format!("{name}.sh"));
        fs::write(
            &script,
            format!("#!/bin/sh\ntouch '{}'\ncat\n", witness.display()),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        (script, witness)
    }
}

fn arguments<'text>(texts: &[&'text str]) -> Vec<&'text OsStr> {
    texts.iter().map(|text| OsStr::new(*text)).collect()
}

fn folder(path: &Path) -> Folder {
    Folder::chosen(path.to_str().unwrap()).unwrap()
}

fn offered(inspection: FolderInspection) -> blossom_application::worktree::WorktreeBase {
    match inspection {
        FolderInspection::Offered(base) => base,
        other => panic!("a repository that can take a worktree was expected, not {other:?}"),
    }
}

#[test]
fn a_repository_is_offered_with_the_commit_and_branch_the_folder_is_on_and_what_does_not_travel() {
    let scene = Scene::new("offered");
    let head = scene.head(&scene.repository);

    let clean = offered(scene.inspect(&scene.repository));
    assert_eq!(clean.repository, scene.repository_folder());
    assert_eq!(clean.within, "");
    assert_eq!(clean.commit, head);
    assert_eq!(clean.branch.as_deref(), Some("main"));
    assert!(!clean.has_changes && !clean.has_submodules);

    scene.write(".env", "SECRET=1\n");
    assert!(!offered(scene.inspect(&scene.repository)).has_changes);
    scene.write("notes.md", "draft\n");
    let below = offered(scene.inspect(&scene.repository.join("apps/web")));
    assert_eq!(below.within, "apps/web");
    assert!(below.has_changes);

    scene.write(".gitmodules", "");
    assert!(offered(scene.inspect(&scene.repository)).has_submodules);

    scene.run(&scene.repository, &["checkout", "--quiet", "--detach"]);
    assert_eq!(offered(scene.inspect(&scene.repository)).branch, None);
}

#[test]
fn a_folder_that_cannot_take_a_worktree_says_why() {
    let scene = Scene::new("unoffered");
    let plain = scene.folder.0.join("plain");
    fs::create_dir_all(&plain).unwrap();
    assert_eq!(scene.inspect(&plain), FolderInspection::NotARepository);

    let bare = scene.folder.0.join("bare.git");
    scene.run(
        &scene.folder.0,
        &["init", "--quiet", "--bare", bare.to_str().unwrap()],
    );
    assert_eq!(scene.inspect(&bare), FolderInspection::Bare);

    let unborn = scene.folder.0.join("unborn");
    fs::create_dir_all(&unborn).unwrap();
    scene.run(&unborn, &["init", "--quiet"]);
    assert_eq!(scene.inspect(&unborn), FolderInspection::Unborn);

    let dotfiles = scene.home.join("notes");
    fs::create_dir_all(&dotfiles).unwrap();
    scene.run(&scene.home, &["init", "--quiet"]);
    assert_eq!(scene.inspect(&dotfiles), FolderInspection::NotARepository);

    scene.run(&scene.repository, &["checkout", "--quiet", "-b", "other"]);
    scene.write("README.md", "Other\n");
    scene.commit("Other");
    scene.run(&scene.repository, &["checkout", "--quiet", "main"]);
    scene.write("README.md", "Main\n");
    scene.commit("Main");
    let merged = scene.attempt(&scene.repository, &["merge", "other"]);
    assert!(!merged.is_success);
    assert_eq!(scene.inspect(&scene.repository), FolderInspection::Midway);

    assert_eq!(
        perform(
            None,
            &scene.home,
            WorktreeTask::Inspect(scene.repository_folder())
        ),
        WorktreeReport::Inspected {
            folder: scene.repository_folder(),
            inspection: FolderInspection::Unreadable(GitFault::Missing),
        }
    );
}

#[test]
fn a_worktree_is_made_next_to_the_repository_on_a_new_branch_at_the_commit_shown() {
    let scene = Scene::new("made");
    let commit = scene.head(&scene.repository);
    scene.write("README.md", "Changed and not committed\n");
    scene.write(".env", "SECRET=1\n");

    let made = making::make(
        &scene.git,
        &scene.order("Fix the flaky notch tests", false),
        EpochMilliseconds(7),
    )
    .unwrap();
    let place = scene.folder.0.join("code").join("blossom.worktrees");
    let worktree = fs::canonicalize(&scene.folder.0)
        .unwrap()
        .join("code/blossom.worktrees/fix-the-flaky-notch-tests");

    assert_eq!(made.folder, folder(&worktree));
    assert_eq!(made.name.branch(), "blossom/fix-the-flaky-notch-tests");
    assert_eq!(made.repository, scene.repository_folder());
    assert_eq!(made.made_at, EpochMilliseconds(7));
    assert!(place.is_dir());
    assert_eq!(scene.head(&worktree), commit);
    assert_eq!(
        scene.run(&worktree, &["symbolic-ref", "--short", "HEAD"]),
        "blossom/fix-the-flaky-notch-tests"
    );
    assert_eq!(
        fs::read_to_string(worktree.join("README.md")).unwrap(),
        "Blossom\n"
    );
    assert!(!worktree.join(".env").exists());
    assert_eq!(scene.check(&made), Some(WorktreeCheck::Removable));
    assert_eq!(
        offered(scene.inspect(&worktree)).repository,
        scene.repository_folder()
    );
}

#[test]
fn a_proposed_name_that_is_taken_is_numbered_and_a_typed_one_is_refused() {
    let scene = Scene::new("taken");
    scene.make("fix tests");
    let place = scene.folder.0.join("code").join("blossom.worktrees");
    fs::create_dir_all(place.join("fix-tests-2")).unwrap();

    let numbered = making::make(
        &scene.git,
        &scene.order("fix tests", false),
        EpochMilliseconds(0),
    )
    .unwrap();
    assert_eq!(numbered.name.text(), "fix-tests-3");

    assert!(matches!(
        making::make(
            &scene.git,
            &scene.order("fix tests", true),
            EpochMilliseconds(0)
        ),
        Err(WorktreeFailure::FolderTaken(_))
    ));
    scene.run(&scene.repository, &["branch", "blossom/release"]);
    assert_eq!(
        making::make(
            &scene.git,
            &scene.order("release", true),
            EpochMilliseconds(0)
        ),
        Err(WorktreeFailure::BranchTaken("blossom/release".to_owned()))
    );
    let Err(WorktreeFailure::FolderTaken(taken)) = making::make(
        &scene.git,
        &scene.order("fix tests 2", true),
        EpochMilliseconds(0),
    ) else {
        panic!("the folder was expected to be taken");
    };
    assert!(taken.ends_with("/blossom.worktrees/fix-tests-2"));
    assert!(!scene.has_branch("blossom/fix-tests-2"));
}

#[test]
fn a_hostile_name_reaches_git_as_a_plain_branch_and_folder() {
    let scene = Scene::new("hostile");
    for typed in [
        "--force",
        "-b main",
        "with spaces",
        "../../outside",
        "~home",
        "refs:heads",
        "naïve ünïcødé",
        &"x".repeat(300),
    ] {
        let name = WorktreeName::of(typed).unwrap();
        let made = scene.make(name.text());
        assert!(scene.has_branch(&name.branch()), "{typed:?}");
        assert!(Path::new(made.folder.path()).is_dir(), "{typed:?}");
        assert!(made.folder.path().contains("/blossom.worktrees/"));
    }
    assert!(!scene.folder.0.join("outside").exists());
}

#[test]
fn what_git_says_when_it_cannot_make_one_comes_back_without_anything_made() {
    let scene = Scene::new("refused");
    let order = WorktreeOrder {
        commit: "0".repeat(40),
        ..scene.order("fix tests", true)
    };

    let Err(WorktreeFailure::Git(GitFault::Failed(said))) =
        making::make(&scene.git, &order, EpochMilliseconds(0))
    else {
        panic!("git was expected to refuse");
    };
    assert!(!said.is_empty());
    assert!(!said.chars().any(char::is_control));
    assert!(!scene.has_branch("blossom/fix-tests"));
}

#[test]
fn every_kind_of_work_keeps_a_worktree() {
    let scene = Scene::new("kept");

    let modified = scene.make("modified");
    fs::write(
        Path::new(modified.folder.path()).join("README.md"),
        "Edited\n",
    )
    .unwrap();
    assert_eq!(
        scene.check(&modified),
        Some(WorktreeCheck::Kept(Keeping::Changes))
    );

    let untracked = scene.make("untracked");
    fs::create_dir_all(Path::new(untracked.folder.path()).join("deep/inside")).unwrap();
    fs::write(
        Path::new(untracked.folder.path()).join("deep/inside/new.md"),
        "New\n",
    )
    .unwrap();
    assert_eq!(
        scene.check(&untracked),
        Some(WorktreeCheck::Kept(Keeping::Changes))
    );

    let ignored = scene.make("ignored");
    fs::write(Path::new(ignored.folder.path()).join(".env"), "SECRET=1\n").unwrap();
    assert_eq!(scene.check(&ignored), Some(WorktreeCheck::Removable));

    let stashed = scene.make("stashed");
    let stashed_folder = Path::new(stashed.folder.path());
    fs::write(stashed_folder.join("README.md"), "Stashed\n").unwrap();
    scene.run(stashed_folder, &["stash", "push", "--quiet"]);
    assert_eq!(
        scene.check(&stashed),
        Some(WorktreeCheck::Kept(Keeping::Stash))
    );

    let committed = scene.make("committed");
    scene.commit_in(Path::new(committed.folder.path()), "Only here");
    assert_eq!(
        scene.check(&committed),
        Some(WorktreeCheck::Kept(Keeping::Commits(1)))
    );

    let locked = scene.make("locked");
    scene.run(
        &scene.repository,
        &["worktree", "lock", "--", locked.folder.path()],
    );
    assert_eq!(
        scene.check(&locked),
        Some(WorktreeCheck::Kept(Keeping::Locked))
    );

    let orphaned = scene.make("orphaned");
    let orphaned_folder = Path::new(orphaned.folder.path());
    scene.commit_in(orphaned_folder, "On no branch at the end");
    scene.run(orphaned_folder, &["checkout", "--quiet", "--detach"]);
    scene.run(&scene.repository, &["branch", "-D", "blossom/orphaned"]);
    assert_eq!(
        scene.check(&orphaned),
        Some(WorktreeCheck::Kept(Keeping::Commits(1)))
    );

    let with_submodules = scene.make("with submodules");
    fs::write(
        Path::new(with_submodules.folder.path()).join(".gitmodules"),
        "",
    )
    .unwrap();
    scene.commit_in(Path::new(with_submodules.folder.path()), "Submodules");
    scene.run(
        &scene.repository,
        &["merge", "--quiet", "--ff-only", "blossom/with-submodules"],
    );
    assert_eq!(
        scene.check(&with_submodules),
        Some(WorktreeCheck::Kept(Keeping::Submodules))
    );
}

#[test]
fn commits_found_on_another_branch_or_remote_leave_nothing_to_lose() {
    let scene = Scene::new("contained");

    let merged = scene.make("merged");
    scene.commit_in(Path::new(merged.folder.path()), "Merged later");
    scene.run(
        &scene.repository,
        &["merge", "--quiet", "--ff-only", "blossom/merged"],
    );
    assert_eq!(scene.check(&merged), Some(WorktreeCheck::Removable));

    let pushed = scene.make("pushed");
    scene.commit_in(Path::new(pushed.folder.path()), "Pushed");
    let commit = scene.head(Path::new(pushed.folder.path()));
    scene.run(
        &scene.repository,
        &["update-ref", "refs/remotes/origin/blossom/pushed", &commit],
    );
    assert_eq!(scene.check(&pushed), Some(WorktreeCheck::Removable));

    let deleted = scene.make("deleted");
    scene.run(
        Path::new(deleted.folder.path()),
        &["checkout", "--quiet", "--detach"],
    );
    scene.run(&scene.repository, &["branch", "-D", "blossom/deleted"]);
    assert_eq!(scene.check(&deleted), Some(WorktreeCheck::Removable));
}

#[test]
fn reading_a_folder_and_checking_a_worktree_leave_the_index_as_it_was() {
    let scene = Scene::new("index");
    let made = scene.make("index");
    let worktree = Path::new(made.folder.path());
    let index = scene.run(
        worktree,
        &["rev-parse", "--path-format=absolute", "--git-path", "index"],
    );
    fs::write(scene.repository.join("README.md"), "Blossom\n").unwrap();
    fs::write(worktree.join("README.md"), "Blossom\n").unwrap();
    let before = [
        fs::read(scene.repository.join(".git/index")).unwrap(),
        fs::read(&index).unwrap(),
    ];
    let modified = [
        fs::metadata(scene.repository.join(".git/index"))
            .unwrap()
            .modified()
            .unwrap(),
        fs::metadata(&index).unwrap().modified().unwrap(),
    ];

    offered(scene.inspect(&scene.repository));
    assert_eq!(scene.check(&made), Some(WorktreeCheck::Removable));

    assert_eq!(
        [
            fs::read(scene.repository.join(".git/index")).unwrap(),
            fs::read(&index).unwrap(),
        ],
        before
    );
    assert_eq!(
        [
            fs::metadata(scene.repository.join(".git/index"))
                .unwrap()
                .modified()
                .unwrap(),
            fs::metadata(&index).unwrap().modified().unwrap(),
        ],
        modified
    );
}

#[test]
fn a_worktree_removed_by_hand_is_only_forgotten() {
    let scene = Scene::new("by-hand");
    let made = scene.make("by hand");
    fs::remove_dir_all(made.folder.path()).unwrap();

    assert_eq!(scene.check(&made), None);
    assert_eq!(
        removal::remove(&scene.git, made.clone()),
        WorktreeReport::Gone(made.folder)
    );
    assert!(scene.repository.join(".git/worktrees/by-hand").is_dir());
    assert!(scene.has_branch("blossom/by-hand"));
}

#[test]
fn removing_takes_the_folder_and_the_branch_only_when_it_is_merged() {
    let scene = Scene::new("removed");

    let untouched = scene.make("untouched");
    assert_eq!(
        removal::remove(&scene.git, untouched.clone()),
        WorktreeReport::Removed {
            folder: untouched.folder.clone(),
            is_branch_kept: false,
        }
    );
    assert!(!Path::new(untouched.folder.path()).exists());
    assert!(!scene.has_branch("blossom/untouched"));

    let pushed = scene.make("pushed");
    scene.commit_in(Path::new(pushed.folder.path()), "Pushed only");
    let commit = scene.head(Path::new(pushed.folder.path()));
    scene.run(
        &scene.repository,
        &["update-ref", "refs/remotes/origin/blossom/pushed", &commit],
    );
    assert_eq!(
        removal::remove(&scene.git, pushed.clone()),
        WorktreeReport::Removed {
            folder: pushed.folder.clone(),
            is_branch_kept: true,
        }
    );
    assert!(scene.has_branch("blossom/pushed"));

    let changed = scene.make("changed");
    fs::write(Path::new(changed.folder.path()).join("new.md"), "New\n").unwrap();
    assert_eq!(
        removal::remove(&scene.git, changed.clone()),
        WorktreeReport::Checked {
            folder: changed.folder.clone(),
            check: WorktreeCheck::Kept(Keeping::Changes),
        }
    );
    assert!(Path::new(changed.folder.path()).join("new.md").exists());
}

#[test]
fn nothing_the_repository_configures_runs_but_the_filters_a_checkout_needs() {
    let scene = Scene::new("hostile-configuration");
    let (monitor, monitored) = scene.witness("fsmonitor");
    let (hook, hooked) = scene.witness("hook");
    let (external, diffed) = scene.witness("external");
    let (global, globally_filtered) = scene.witness("global-filter");
    let (local, locally_filtered) = scene.witness("local-filter");
    let (impostor, impersonated) = scene.witness("impostor");
    let hooks = scene.folder.0.join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    for name in ["post-checkout", "pre-commit", "reference-transaction"] {
        fs::copy(&hook, hooks.join(name)).unwrap();
        fs::copy(&hook, scene.repository.join(".git/hooks").join(name)).unwrap();
    }
    scene.write(
        ".gitattributes",
        "*.txt filter=global\n*.md filter=local\n*.json filter=Global\n",
    );
    scene.write("data.json", "{}\n");
    scene.write("notes.txt", "notes\n");
    scene.commit("Attributes");
    fs::write(
        scene.home.join(".gitconfig"),
        format!(
            "[filter \"global\"]\n\tsmudge = {}\n\tclean = cat\n\trequired = true\n",
            global.display()
        ),
    )
    .unwrap();
    for (key, value) in [
        ("core.fsmonitor", monitor.display().to_string()),
        ("core.hooksPath", hooks.display().to_string()),
        ("diff.external", external.display().to_string()),
        ("filter.local.smudge", local.display().to_string()),
        ("filter.local.process", local.display().to_string()),
        ("filter.local.required", "true".to_owned()),
        ("filter.global.smudge", impostor.display().to_string()),
        ("filter.Global.smudge", impostor.display().to_string()),
    ] {
        scene.run(&scene.repository, &["config", "--local", key, &value]);
    }

    offered(scene.inspect(&scene.repository));
    let made = scene.make("configured");
    fs::write(Path::new(made.folder.path()).join("README.md"), "Edited\n").unwrap();
    assert_eq!(
        scene.check(&made),
        Some(WorktreeCheck::Kept(Keeping::Changes))
    );
    fs::write(Path::new(made.folder.path()).join("README.md"), "Blossom\n").unwrap();
    removal::remove(&scene.git, made);

    assert!(!monitored.exists());
    assert!(!hooked.exists());
    assert!(!diffed.exists());
    assert!(globally_filtered.exists());
    assert!(!locally_filtered.exists());
    assert!(!impersonated.exists());
}
