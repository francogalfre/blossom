use std::collections::BTreeSet;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_harness::{Access, Answer, LoadedPlugin, Question, Recorded, TemporaryFolder};

const PACKAGE: &str = "blossom-manifest";
const PATHS: [&str; 3] = [
    "~/.config/blossom/manifest/package.json",
    "~/.config/blossom/manifest/Cargo.toml",
    "~/.config/blossom/manifest/pyproject.toml",
];
const LARGE_FILE_SIZE: u64 = 1024 * 1024 + 1;

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(name);
        fs::create_dir_all(folder.path().join("home/.config/blossom")).unwrap();
        fs::create_dir_all(folder.path().join("project")).unwrap();
        Self { folder }
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join("home")
    }

    fn project(&self) -> PathBuf {
        self.folder.path().join("project")
    }

    fn chosen(self) -> Self {
        symlink(self.project(), self.path().join(".config/blossom/manifest")).unwrap();
        self
    }

    fn with(self, name: &str, content: &[u8]) -> Self {
        fs::write(self.project().join(name), content).unwrap();
        self
    }
}

#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms(PACKAGE);
}

#[test]
fn it_asks_to_read_three_files_of_one_folder_and_only_contributes_an_indicator() {
    let home = Home::new("manifest-describe");
    let manifest = loaded(&home.path());
    let description = manifest.description();

    assert_eq!(description.display_name, "Manifest");
    assert_eq!(description.asks, granted());
    assert!(description.contributions.has_indicator);
    assert!(!description.contributions.has_panel);
    assert!(description.contributions.commands.is_empty());
}

#[test]
fn without_its_files_it_reads_nothing_and_says_so() {
    let home = Home::new("manifest-refused").chosen().with(
        "package.json",
        br#"{ "name": "blossom", "version": "1.2.3" }"#,
    );

    assert_eq!(
        said(&home.path(), &Access::default()),
        ("Manifest".to_owned(), "Not granted".to_owned())
    );
}

#[test]
fn a_folder_with_no_manifest_or_no_link_is_said_as_such() {
    let missing = Home::new("manifest-missing");
    let empty = Home::new("manifest-empty")
        .chosen()
        .with("README.md", b"# A project");

    for home in [&missing, &empty] {
        assert_eq!(
            said(&home.path(), &granted()),
            ("Manifest".to_owned(), "No manifest".to_owned())
        );
    }
}

#[test]
fn it_names_the_kind_the_name_and_the_version_of_each_manifest() {
    let node = Home::new("manifest-node")
        .chosen()
        .with("package.json", include_bytes!("../fixtures/node.json"));
    let rust = Home::new("manifest-rust")
        .chosen()
        .with("Cargo.toml", include_bytes!("../fixtures/crate.toml"));
    let workspace = Home::new("manifest-workspace")
        .chosen()
        .with("Cargo.toml", include_bytes!("../fixtures/workspace.toml"));
    let python = Home::new("manifest-python")
        .chosen()
        .with("pyproject.toml", include_bytes!("../fixtures/project.toml"));
    let poetry = Home::new("manifest-poetry")
        .chosen()
        .with("pyproject.toml", include_bytes!("../fixtures/poetry.toml"));

    assert_eq!(said(&node.path(), &granted()), kind("Node", "notes 2.4.1"));
    assert_eq!(said(&rust.path(), &granted()), kind("Rust", "ledger 0.9.0"));
    assert_eq!(
        said(&workspace.path(), &granted()),
        kind("Rust", "workspace 0.1.0")
    );
    assert_eq!(
        said(&python.path(), &granted()),
        kind("Python", "weather 1.0.0")
    );
    assert_eq!(
        said(&poetry.path(), &granted()),
        kind("Python", "tides 3.1")
    );
}

#[test]
fn the_first_manifest_found_wins_and_a_missing_version_leaves_the_name() {
    let both = Home::new("manifest-both")
        .chosen()
        .with("package.json", br#"{ "name": "front" }"#)
        .with(
            "Cargo.toml",
            b"[package]\nname = \"back\"\nversion = \"1.0.0\"\n",
        );
    let inherited = Home::new("manifest-inherited")
        .chosen()
        .with(
            "Cargo.toml",
            b"[package]\nname = 'member' # a comment\nversion.workspace = true\n\n[package.metadata]\nversion = \"9.9.9\"\n\n[[bin]]\nname = \"other\"\n",
        );
    let unnamed = Home::new("manifest-unnamed")
        .chosen()
        .with("pyproject.toml", b"[tool.ruff]\nline-length = 100\n");

    assert_eq!(said(&both.path(), &granted()), kind("Node", "front"));
    assert_eq!(said(&inherited.path(), &granted()), kind("Rust", "member"));
    assert_eq!(said(&unnamed.path(), &granted()), kind("Python", "Unnamed"));
}

#[test]
fn a_hostile_manifest_is_shown_plain_cut_or_unreadable_and_never_fails() {
    let reordering = Home::new("manifest-reordering").chosen().with(
        "package.json",
        "{ \"name\": \"evil\\u202etxt.exe\\u0007\\u200b\", \"version\": \"\\u001b[31m1.0\" }"
            .as_bytes(),
    );
    let escaped = Home::new("manifest-escaped").chosen().with(
        "Cargo.toml",
        "[package]\nname = \"a\\\"b\u{2066}c\"\nversion = \"1\u{0}2\"\n".as_bytes(),
    );
    let long = Home::new("manifest-long").chosen().with(
        "package.json",
        format!(
            r#"{{ "name": "{}", "version": "1.0.0" }}"#,
            "n".repeat(5000)
        )
        .as_bytes(),
    );
    let empty = Home::new("manifest-blank").chosen().with(
        "package.json",
        br#"{ "name": "\u200b \u202e", "version": "" }"#,
    );
    let versioned = Home::new("manifest-versioned").chosen().with(
        "package.json",
        br#"{ "name": "tool", "version": "1.2.3-beta.1+build.20261201" }"#,
    );
    let broken = Home::new("manifest-broken")
        .chosen()
        .with("package.json", br#"{ "name": "#);
    let numbered = Home::new("manifest-numbered")
        .chosen()
        .with("package.json", br#"{ "name": 42 }"#);
    let binary = Home::new("manifest-binary")
        .chosen()
        .with("package.json", &[0xff, 0xfe, 0x00, 0x7b]);
    let folder = Home::new("manifest-folder").chosen();
    fs::create_dir(folder.project().join("package.json")).unwrap();
    let large = Home::new("manifest-large").chosen();
    File::create(large.project().join("package.json"))
        .unwrap()
        .set_len(LARGE_FILE_SIZE)
        .unwrap();

    assert_eq!(
        said(&reordering.path(), &granted()),
        kind("Node", "evil txt.exe [31m1.0")
    );
    assert_eq!(said(&escaped.path(), &granted()), kind("Rust", "a\"b c"));
    assert_eq!(
        said(&long.path(), &granted()),
        kind("Node", &format!("{} 1.0.0", "n".repeat(26)))
    );
    assert_eq!(said(&empty.path(), &granted()), kind("Node", "Unnamed"));
    assert_eq!(said(&versioned.path(), &granted()), kind("Node", "tool"));
    for unreadable in [&broken, &numbered, &binary, &folder] {
        assert_eq!(
            said(&unreadable.path(), &granted()),
            ("Manifest".to_owned(), "Unreadable".to_owned())
        );
    }
    assert_eq!(
        said(&large.path(), &granted()),
        ("Manifest".to_owned(), "Too large".to_owned())
    );
}

#[test]
fn a_manifest_that_is_a_link_is_read_where_it_leads() {
    let home = Home::new("manifest-linked").chosen();
    let elsewhere = home.folder.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(
        elsewhere.join("Cargo.toml"),
        "[package]\nname = \"elsewhere\"\nversion = \"0.0.1\"\n",
    )
    .unwrap();
    symlink(
        elsewhere.join("Cargo.toml"),
        home.project().join("Cargo.toml"),
    )
    .unwrap();

    assert_eq!(
        said(&home.path(), &granted()),
        kind("Rust", "elsewhere 0.0.1")
    );
}

fn loaded(home: &Path) -> LoadedPlugin {
    LoadedPlugin::start(PACKAGE, home, Arc::new(Recorded::new([])))
}

fn said(home: &Path, access: &Access) -> (String, String) {
    match loaded(home).ask(Question::Indicator, access) {
        Ok(Answer::Indicator(Some(indicator))) => (indicator.label, indicator.value),
        other => panic!("the indicator was not answered: {other:?}"),
    }
}

fn kind(label: &str, value: &str) -> (String, String) {
    (label.to_owned(), value.to_owned())
}

fn granted() -> Access {
    Access {
        hosts: BTreeSet::new(),
        paths: PATHS.into_iter().map(str::to_owned).collect(),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    }
}
