use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Block, FolderName, LoadedPlugin, Panel, Question, Recorded, Row,
    TemporaryFolder,
};

const PACKAGE: &str = "blossom-todos";
const LARGE_FILE_SIZE: u64 = 300 * 1024;

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(name);
        fs::create_dir_all(folder.path().join("home")).unwrap();
        fs::create_dir_all(folder.path().join("elsewhere")).unwrap();
        fs::write(
            folder.path().join("elsewhere/secret.rs"),
            "// TODO secret\n",
        )
        .unwrap();
        Self { folder }
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join("home")
    }

    fn project(&self) -> PathBuf {
        self.path().join("project")
    }

    fn chosen(self) -> Self {
        fs::create_dir_all(self.project()).unwrap();
        self
    }

    fn with(self, path: &str, content: &[u8]) -> Self {
        let file = self.project().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
        self
    }

    fn furnished(self) -> Self {
        let home = self
            .chosen()
            .with("README.md", b"- TODO write the guide\n")
            .with(
                "src/main.rs",
                b"fn main() {}\n// TODO: say hello\n// FIXME(owner): it is broken\nlet TODOS = MY_TODO;\n",
            )
            .with("node_modules/library/index.js", b"// TODO in a dependency\n")
            .with("target/debug/built.rs", b"// TODO in a build\n")
            .with(".git/HEAD", b"TODO in the metadata\n")
            .with(".env", b"# TODO rotate the key\n");
        let elsewhere = home.folder.path().join("elsewhere");
        symlink(elsewhere.join("secret.rs"), home.project().join("link.rs")).unwrap();
        symlink(&elsewhere, home.project().join("linked")).unwrap();
        home
    }
}

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_to_read_one_folder_and_contributes_an_indicator_and_a_panel() {
    let home = Home::new("todos-describe");
    let todos = loaded(&home.path());
    let description = todos.description();

    assert_eq!(description.display_name, "Todos");
    assert_eq!(description.asks, Access::default());
    assert_eq!(
        description
            .folders
            .iter()
            .map(|folder| folder.name.0.as_str())
            .collect::<Vec<_>>(),
        ["folder"]
    );
    assert!(description.contributions.has_indicator);
    assert!(description.contributions.has_panel);
    assert!(description.contributions.commands.is_empty());
}

#[test]
fn without_its_folder_it_reads_nothing_and_says_what_it_needs() {
    let refused = Home::new("todos-refused").furnished();
    let missing = Home::new("todos-missing");

    assert_eq!(
        value(&refused.path(), &Access::default()),
        "Choose a folder"
    );
    let panel = panel(&refused.path(), &Access::default());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("Choose its folder in Settings to look")
    );
    assert_eq!(
        panel.blocks,
        [Block::Chips(vec!["Choose a folder".to_owned()])]
    );
    assert_eq!(value(&missing.path(), &granted()), "No folder");
}

#[test]
fn it_counts_the_marks_of_the_folder_and_lists_them_with_file_and_line() {
    let home = Home::new("todos-counted").furnished();

    assert_eq!(value(&home.path(), &granted()), "3");
    let panel = panel(&home.path(), &granted());
    assert_eq!(panel.subtitle.as_deref(), Some("3 marks in 2 files"));
    assert_eq!(
        rows(&panel),
        [
            ("README.md", "line 1", "- TODO write the guide"),
            ("src/main.rs", "line 2", "// TODO: say hello"),
            ("src/main.rs", "line 3", "// FIXME(owner): it is broken"),
        ]
    );
}

#[test]
fn hostile_files_are_shown_plain_skipped_or_counted_as_a_partial_look() {
    let home = Home::new("todos-hostile")
        .chosen()
        .with(
            "evil\u{202e}sr.exe",
            "// TODO \u{1b}[31mred\u{7}\u{200b} and \u{2066}hidden\n".as_bytes(),
        )
        .with("binary.bin", &[0xff, 0xfe, b'T', b'O', b'D', b'O', 0x00]);
    File::create(home.project().join("large.txt"))
        .unwrap()
        .set_len(LARGE_FILE_SIZE)
        .unwrap();

    assert_eq!(value(&home.path(), &granted()), "1+");
    let panel = panel(&home.path(), &granted());
    assert_eq!(
        panel.subtitle.as_deref(),
        Some("1 mark in 1 file read before it stopped at a limit")
    );
    assert_eq!(
        rows(&panel),
        [("evil sr.exe", "line 1", "// TODO [31mred and hidden")]
    );
}

#[test]
fn a_folder_too_wide_too_deep_or_too_heavy_is_looked_at_only_up_to_its_limits() {
    let mut wide = Home::new("todos-wide").chosen();
    for index in 0..2100 {
        wide = wide.with(&format!("notes/{}/{index}.txt", index % 3), b"TODO\n");
    }
    let deep_path = (0..20).map(|depth| depth.to_string()).collect::<Vec<_>>();
    let deep = Home::new("todos-deep")
        .chosen()
        .with(&format!("{}/deep.txt", deep_path.join("/")), b"TODO\n")
        .with("top.txt", b"TODO\n");
    let mut heavy = Home::new("todos-heavy").chosen();
    let full_of_marks = "TODO FIXME TODO\n".repeat(16 * 1024);
    for index in 0..40 {
        heavy = heavy.with(&format!("{index}.txt"), full_of_marks.as_bytes());
    }

    let mut binary = Home::new("todos-binary").chosen();
    let not_text = [0xff_u8; 256 * 1024];
    for index in 0..40 {
        binary = binary.with(&format!("{index}.bin"), &not_text);
    }

    assert_eq!(value(&binary.path(), &granted()), "0+");
    assert_eq!(value(&wide.path(), &granted()), "2000+");
    assert_eq!(value(&deep.path(), &granted()), "1+");
    assert_eq!(
        value(&heavy.path(), &granted()),
        format!("{}+", 32 * 16 * 1024)
    );
}

fn loaded(home: &Path) -> LoadedPlugin {
    LoadedPlugin::start(PACKAGE, home, Arc::new(Recorded::new([])))
}

fn value(home: &Path, access: &Access) -> String {
    match loaded(home).ask(Question::Indicator, access) {
        Ok(Answer::Indicator(Some(indicator))) => {
            assert_eq!(indicator.label, "Todos");
            indicator.value
        }
        other => panic!("the indicator was not answered: {other:?}"),
    }
}

fn panel(home: &Path, access: &Access) -> Panel {
    match loaded(home).ask(Question::Panel, access) {
        Ok(Answer::Panel(panel)) => panel,
        other => panic!("the panel was not answered: {other:?}"),
    }
}

fn rows(panel: &Panel) -> Vec<(&str, &str, &str)> {
    let [Block::Rows(rows)] = panel.blocks.as_slice() else {
        panic!("the panel has no rows: {panel:?}");
    };
    rows.iter()
        .map(
            |Row {
                 title,
                 subtitle,
                 value,
                 ..
             }| {
                (
                    title.as_str(),
                    value.as_deref().unwrap_or_default(),
                    subtitle.as_deref().unwrap_or_default(),
                )
            },
        )
        .collect()
}

fn granted() -> Access {
    Access {
        folders: BTreeMap::from([(FolderName("folder".to_owned()), "~/project".to_owned())]),
        ..Access::default()
    }
}
