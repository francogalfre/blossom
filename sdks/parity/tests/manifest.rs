use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use blossom_harness::{Access, Question, TemporaryFolder};
use blossom_parity::Pair;

const PATHS: [&str; 3] = [
    "~/.config/blossom/manifest/package.json",
    "~/.config/blossom/manifest/Cargo.toml",
    "~/.config/blossom/manifest/pyproject.toml",
];
const PORTS: [&str; 2] = [
    "@blossom/assemblyscript-manifest",
    "@blossom/javascript-manifest",
];
const LARGE_FILE_SIZE: u64 = 1024 * 1024 + 1;
const FIXTURES: [(&str, &[u8]); 5] = [
    (
        "package.json",
        include_bytes!("../../../plugins/manifest/fixtures/node.json"),
    ),
    (
        "Cargo.toml",
        include_bytes!("../../../plugins/manifest/fixtures/crate.toml"),
    ),
    (
        "Cargo.toml",
        include_bytes!("../../../plugins/manifest/fixtures/workspace.toml"),
    ),
    (
        "pyproject.toml",
        include_bytes!("../../../plugins/manifest/fixtures/project.toml"),
    ),
    (
        "pyproject.toml",
        include_bytes!("../../../plugins/manifest/fixtures/poetry.toml"),
    ),
];

struct Home {
    folder: TemporaryFolder,
}

impl Home {
    fn new() -> Self {
        let folder = TemporaryFolder::new("parity-manifest");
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

    fn said_alike(&self) {
        for port in PORTS {
            let pair = Pair::start("blossom-manifest", port, &self.path(), &[]);
            for access in [Access::default(), granted()] {
                pair.ask(Question::Indicator, &access);
            }
        }
    }
}

#[test]
fn every_port_says_the_same_without_a_manifest_or_a_link() {
    Home::new().said_alike();
    Home::new()
        .chosen()
        .with("README.md", b"# A project")
        .said_alike();
}

#[test]
fn every_port_says_the_same_of_each_recorded_manifest() {
    for (name, content) in FIXTURES {
        Home::new().chosen().with(name, content).said_alike();
    }
}

#[test]
fn every_port_says_the_same_of_the_first_manifest_and_of_missing_names_and_versions() {
    Home::new()
        .chosen()
        .with("package.json", br#"{ "name": "front" }"#)
        .with(
            "Cargo.toml",
            b"[package]\nname = \"back\"\nversion = \"1.0.0\"\n",
        )
        .said_alike();
    Home::new()
        .chosen()
        .with(
            "Cargo.toml",
            b"[package]\nname = 'member' # a comment\nversion.workspace = true\n\n[package.metadata]\nversion = \"9.9.9\"\n\n[[bin]]\nname = \"other\"\n",
        )
        .said_alike();
    Home::new()
        .chosen()
        .with("pyproject.toml", b"[tool.ruff]\nline-length = 100\n")
        .said_alike();
}

#[test]
fn every_port_says_the_same_of_hostile_manifests() {
    let long = format!(
        r#"{{ "name": "{}", "version": "1.0.0" }}"#,
        "n".repeat(5000)
    );
    let manifests: [(&str, &[u8]); 14] = [
        (
            "package.json",
            "{ \"name\": \"evil\\u202etxt.exe\\u0007\\u200b\", \"version\": \"\\u001b[31m1.0\" }"
                .as_bytes(),
        ),
        (
            "Cargo.toml",
            "[package]\nname = \"a\\\"b\u{2066}c\"\nversion = \"1\u{0}2\"\n".as_bytes(),
        ),
        ("package.json", long.as_bytes()),
        (
            "package.json",
            br#"{ "name": "\u200b \u202e", "version": "" }"#,
        ),
        (
            "package.json",
            br#"{ "name": "tool", "version": "1.2.3-beta.1+build.20261201" }"#,
        ),
        ("package.json", br#"{ "name": "#),
        ("package.json", br#"{ "name": 42 }"#),
        ("package.json", br#"{ "name": null, "version": "2.0.0" }"#),
        (
            "package.json",
            br#"{ "name": "\ud83c\udf38 bloom", "version": "1" }"#,
        ),
        (
            "package.json",
            br#"{ "name": { "first": "x" }, "version": "1" }"#,
        ),
        ("package.json", &[0xff, 0xfe, 0x00, 0x7b]),
        (
            "Cargo.toml",
            "[package]\r\nname = \"crlf\"\r\nversion = \"0.1.0\"\r\n".as_bytes(),
        ),
        (
            "Cargo.toml",
            b"[workspace]\nmembers = []\n[workspace.package]\nversion = \"3\"\n",
        ),
        (
            "pyproject.toml",
            b"[project]\nname = \"unterminated\nversion = '1.0' \n",
        ),
    ];
    for (name, content) in manifests {
        Home::new().chosen().with(name, content).said_alike();
    }
    let folder = Home::new().chosen();
    fs::create_dir(folder.project().join("package.json")).unwrap();
    folder.said_alike();
    let large = Home::new().chosen();
    File::create(large.project().join("package.json"))
        .unwrap()
        .set_len(LARGE_FILE_SIZE)
        .unwrap();
    large.said_alike();
}

#[test]
fn the_port_in_javascript_reads_a_package_the_way_serde_reads_it() {
    let manifests: [&[u8]; 6] = [
        br#"["front", "1.0.0"]"#,
        br#"["front"]"#,
        br#"[null, "2.0.0"]"#,
        br#"{ "name": "a\udc00", "version": "1" }"#,
        br#"{ "name": "kept", "\ud800": 1 }"#,
        br#"{ "name": "kept", "notes": "\ud800" }"#,
    ];
    for content in manifests {
        let home = Home::new().chosen().with("package.json", content);
        let pair = Pair::start("blossom-manifest", PORTS[1], &home.path(), &[]);
        pair.ask(Question::Indicator, &granted());
    }
}

#[test]
fn every_port_reads_a_manifest_that_is_a_link_where_it_leads() {
    let home = Home::new().chosen();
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
    home.said_alike();
}

fn granted() -> Access {
    Access {
        paths: PATHS.into_iter().map(str::to_owned).collect(),
        ..Default::default()
    }
}
