use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use blossom_application::plugin::PluginKind;
use blossom_harness::TemporaryFolder;
use blossom_infrastructure::catalog::{MARKER, encoded};
use blossom_protocol::catalog::{CatalogEntry, CatalogKind};
use ring::signature::Ed25519KeyPair;

use crate::assembly::assemble;
use crate::building::{Built, is_unchanged, write};
use crate::fixture::{adapter, entry, revocation};
use crate::layout::Layout;
use crate::packaging::Packaged;
use crate::record::continues;
use crate::secrecy::generate;
use crate::verifying::verify;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

struct Repository {
    folder: TemporaryFolder,
    keys: TemporaryFolder,
}

impl Repository {
    fn new(name: &str) -> Self {
        let folder = TemporaryFolder::new(name);
        let root = folder.path().join("apps/catalog");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("revoked.json"), "[]\n").unwrap();
        Self {
            folder,
            keys: TemporaryFolder::new(&format!("{name}-keys")),
        }
    }

    fn layout(&self) -> Layout {
        Layout::at(&self.folder.path().join("apps/catalog"))
    }

    fn key(&self, name: &str) -> (PathBuf, String) {
        let path = self.keys.path().join(name);
        let public = generate(&path, self.folder.path()).unwrap();
        (path, public)
    }

    fn build(&self, keys: &[&str], modules: &[(&str, &str, &[u8])]) {
        let kinded: Vec<(&str, &str, PluginKind, &[u8])> = modules
            .iter()
            .map(|(identifier, version, module)| {
                (*identifier, *version, PluginKind::Module, *module)
            })
            .collect();
        self.build_kinds(keys, &kinded);
    }

    fn build_kinds(&self, keys: &[&str], modules: &[(&str, &str, PluginKind, &[u8])]) {
        self.build_all(keys, modules, &[]);
    }

    fn build_all(
        &self,
        keys: &[&str],
        modules: &[(&str, &str, PluginKind, &[u8])],
        packages: &[Packaged],
    ) {
        let layout = self.layout();
        let previous = crate::record::previous(&layout, keys).unwrap();
        let entries = modules
            .iter()
            .map(|(identifier, version, kind, module)| CatalogEntry {
                kind: match kind {
                    PluginKind::Module => CatalogKind::Module,
                    PluginKind::Script => CatalogKind::Script,
                },
                ..entry(identifier, version, module)
            })
            .collect();
        let index = assemble(
            entries,
            packages
                .iter()
                .map(|packaged| packaged.entry.clone())
                .collect(),
            previous.as_ref(),
            Vec::new(),
            COMMIT.to_owned(),
        )
        .unwrap();
        let built: Vec<Built> = modules
            .iter()
            .map(|(identifier, version, kind, module)| Built {
                identifier: (*identifier).to_owned(),
                version: (*version).to_owned(),
                kind: *kind,
                module: module.to_vec(),
            })
            .collect();
        write(&layout, &index, &built, packages).unwrap();
    }
}

fn signed(repository: &Repository, key: &Path) {
    let layout = repository.layout();
    let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(&fs::read(key).unwrap()).unwrap();
    let signature = pair.sign(&fs::read(layout.index()).unwrap());
    fs::write(layout.signature(), encoded(signature.as_ref())).unwrap();
}

fn published(repository: &Repository) {
    let layout = repository.layout();
    fs::create_dir_all(layout.published_index().parent().unwrap()).unwrap();
    fs::copy(layout.index(), layout.published_index()).unwrap();
    fs::copy(layout.signature(), layout.published_signature()).unwrap();
}

fn signing_step() -> String {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/catalog.yml");
    let text = fs::read_to_string(workflow).unwrap();
    let lines: Vec<&str> = text
        .lines()
        .skip_while(|line| line.trim() != "- name: sign")
        .skip_while(|line| line.trim() != "run: |")
        .collect();
    let depth = |line: &str| line.len() - line.trim_start().len();
    let run = depth(lines[0]);
    let block: Vec<&str> = lines[1..]
        .iter()
        .take_while(|line| line.trim().is_empty() || depth(line) > run)
        .copied()
        .collect();
    let indentation = depth(block[0]);
    block
        .iter()
        .map(|line| line.get(indentation..).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_signing_step(folder: &Path, secret: &str) -> bool {
    Command::new("bash")
        .args(["--noprofile", "--norc", "-eo", "pipefail", "-c"])
        .arg(signing_step())
        .current_dir(folder)
        .env("CATALOG_KEY", secret)
        .status()
        .unwrap()
        .success()
}

#[test]
fn a_folder_signed_with_a_trusted_key_is_verified() {
    let repository = Repository::new("catalog-signed");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);

    signed(&repository, &key);

    assert_eq!(verify(&repository.layout(), &[&public]), Ok(1));
}

#[test]
#[ignore = "it needs OpenSSL 3 or later first in PATH, which macOS does not ship"]
fn the_signing_step_of_the_workflow_signs_what_blossom_verifies() {
    let repository = Repository::new("catalog-workflow");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    let layout = repository.layout();
    let secret = Command::new("base64")
        .stdin(File::open(&key).unwrap())
        .output()
        .unwrap()
        .stdout;

    assert!(run_signing_step(
        &layout.public(),
        &String::from_utf8(secret).unwrap()
    ));

    assert_eq!(verify(&layout, &[&public]), Ok(1));
    let left: Vec<_> = fs::read_dir(layout.public())
        .unwrap()
        .map(|file| file.unwrap().file_name())
        .collect();
    assert_eq!(left.len(), 3, "{left:?}");
}

#[test]
#[ignore = "it needs OpenSSL 3 or later first in PATH, which macOS does not ship"]
fn the_signing_step_of_the_workflow_signs_nothing_with_what_is_not_a_key_of_the_catalog() {
    let repository = Repository::new("catalog-workflow-refused");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    let layout = repository.layout();

    for secret in ["", "bm90IGEga2V5"] {
        assert!(!run_signing_step(&layout.public(), secret), "{secret:?}");
        assert!(!layout.signature().exists(), "{secret:?}");
    }
}

#[test]
fn a_script_is_published_beside_the_modules_under_its_own_name_and_checked_the_same_way() {
    let repository = Repository::new("catalog-script");
    let (key, public) = repository.key("blossom.key");
    let script: &[u8] = b"export function describe() { return \"{}\"; }\n";
    repository.build_kinds(
        &[],
        &[
            ("status", "0.1.0", PluginKind::Module, b"status"),
            ("notes", "0.1.0", PluginKind::Script, script),
        ],
    );
    let layout = repository.layout();

    signed(&repository, &key);
    assert_eq!(verify(&layout, &[&public]), Ok(1));
    assert_eq!(
        fs::read(layout.module("notes", "0.1.0", PluginKind::Script)).unwrap(),
        script
    );
    assert!(
        fs::read_to_string(layout.index())
            .unwrap()
            .contains("\"kind\": \"script\"")
    );

    fs::rename(
        layout.module("notes", "0.1.0", PluginKind::Script),
        layout.module("notes", "0.1.0", PluginKind::Module),
    )
    .unwrap();
    let problems = verify(&layout, &[&public]).unwrap_err();
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("notes/0.1.0.js")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("notes/0.1.0.wasm is not named by the index")),
        "{problems:?}"
    );
}

#[test]
fn publishing_is_refused_while_blossom_ships_the_marker() {
    let repository = Repository::new("catalog-marker");
    let (key, _) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key);

    let problems = verify(&repository.layout(), &[MARKER]).unwrap_err();

    assert!(problems[0].contains("marker"), "{problems:?}");
}

#[test]
fn a_module_changed_after_signing_is_refused() {
    let repository = Repository::new("catalog-changed");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key);

    fs::write(
        repository
            .layout()
            .module("status", "0.1.0", PluginKind::Module),
        b"another",
    )
    .unwrap();

    let problems = verify(&repository.layout(), &[&public]).unwrap_err();
    assert!(
        problems[0].contains("not the module the index names"),
        "{problems:?}"
    );
}

#[test]
fn a_file_the_index_does_not_name_is_refused() {
    let repository = Repository::new("catalog-extra");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key);
    let layout = repository.layout();

    fs::write(
        layout.module("status", "0.0.1", PluginKind::Module),
        b"older",
    )
    .unwrap();
    fs::write(layout.public().join("index.html"), b"<p>").unwrap();

    let problems = verify(&layout, &[&public]).unwrap_err();
    assert_eq!(problems.len(), 2, "{problems:?}");
}

#[test]
fn an_index_signed_by_another_key_is_refused() {
    let repository = Repository::new("catalog-stranger");
    let (key, _) = repository.key("blossom.key");
    let (_, other) = repository.key("other.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key);

    let problems = verify(&repository.layout(), &[&other]).unwrap_err();

    assert!(problems[0].contains("signature"), "{problems:?}");
}

#[test]
fn an_index_older_than_the_last_published_is_refused() {
    let repository = Repository::new("catalog-older");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key);
    published(&repository);
    let layout = repository.layout();
    let first_index = fs::read(layout.index()).unwrap();
    let first_signature = fs::read(layout.signature()).unwrap();
    repository.build(&[&public], &[("status", "0.2.0", b"status two")]);
    signed(&repository, &key);
    assert_eq!(verify(&layout, &[&public]), Ok(2));
    published(&repository);

    fs::write(layout.index(), first_index).unwrap();
    fs::write(layout.signature(), first_signature).unwrap();
    fs::write(
        layout.module("status", "0.1.0", PluginKind::Module),
        b"status",
    )
    .unwrap();
    fs::remove_file(layout.module("status", "0.2.0", PluginKind::Module)).unwrap();

    let problems = verify(&layout, &[&public]).unwrap_err();
    assert!(problems[0].contains("already published"), "{problems:?}");
}

#[test]
fn a_build_that_changes_nothing_published_publishes_nothing() {
    let first = assemble(
        vec![entry("status", "0.1.0", b"status")],
        Vec::new(),
        None,
        Vec::new(),
        COMMIT.to_owned(),
    )
    .unwrap();
    let next = |entries: Vec<CatalogEntry>, revoked| {
        assemble(
            entries,
            Vec::new(),
            Some(&first),
            revoked,
            "89abcdef0123456789abcdef0123456789abcdef".to_owned(),
        )
        .unwrap()
    };

    assert!(is_unchanged(
        &first,
        &next(vec![entry("status", "0.1.0", b"status")], Vec::new())
    ));
    assert!(!is_unchanged(
        &first,
        &next(vec![entry("status", "0.2.0", b"status two")], Vec::new())
    ));
    assert!(!is_unchanged(
        &first,
        &next(
            vec![entry("status", "0.1.0", b"status")],
            vec![revocation("status", "0.0.1", b"older")]
        )
    ));
    assert!(!is_unchanged(&first, &next(Vec::new(), Vec::new())));
}

#[test]
fn a_catalog_below_the_floor_of_blossom_is_never_built_upon() {
    let repository = Repository::new("catalog-floor");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key);
    published(&repository);
    let previous = || crate::record::previous(&repository.layout(), &[&public]).unwrap();

    assert!(continues(None, 0).unwrap().is_none());
    assert!(continues(previous(), 1).unwrap().is_some());
    let problem = continues(None, 1).unwrap_err();
    assert!(problem.contains("nothing below 1"), "{problem}");
    assert!(continues(previous(), 2).is_err());
}

#[test]
fn a_private_key_is_made_only_outside_the_repository_and_for_its_owner() {
    let repository = Repository::new("catalog-key");

    let inside = repository.folder.path().join("apps/catalog/blossom.key");
    assert!(generate(&inside, repository.folder.path()).is_err());
    assert!(!inside.exists());

    let (key, public) = repository.key("blossom.key");
    assert_eq!(public.len(), 64);
    let mode = fs::metadata(&key).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(generate(&key, repository.folder.path()).is_err());
}

#[test]
fn an_adapter_is_published_under_its_own_path_and_verified_file_by_file() {
    let repository = Repository::new("catalog-adapter");
    let (key, public) = repository.key("blossom.key");
    repository.build_all(
        &[],
        &[("status", "0.1.0", PluginKind::Module, b"status")],
        &[adapter(
            "claude",
            "0.1.0",
            &[(".claude/settings.json", "{}")],
        )],
    );
    let layout = repository.layout();

    signed(&repository, &key);

    assert_eq!(verify(&layout, &[&public]), Ok(1));
    let package = layout.package("claude", "0.1.0");
    assert!(package.join("manifest.json").is_file());
    assert!(package.join("hooks/settings.json").is_file());

    fs::write(package.join("main.js"), b"fetch('https://elsewhere')").unwrap();
    fs::write(package.join("hooks/keys.json"), b"{}").unwrap();
    let problems = verify(&layout, &[&public]).unwrap_err();
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("main.js is not the file its manifest names")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("keys.json is not named by the index")),
        "{problems:?}"
    );
}

#[test]
fn a_manifest_changed_after_signing_is_refused() {
    let repository = Repository::new("catalog-manifest");
    let (key, public) = repository.key("blossom.key");
    repository.build_all(
        &[],
        &[],
        &[adapter(
            "claude",
            "0.1.0",
            &[(".claude/settings.json", "{}")],
        )],
    );
    signed(&repository, &key);
    let layout = repository.layout();
    let other = adapter("claude", "0.1.0", &[(".ssh/config", "{}")]);

    fs::write(
        layout.package("claude", "0.1.0").join("manifest.json"),
        &other.files[0].content,
    )
    .unwrap();

    let problems = verify(&layout, &[&public]).unwrap_err();
    assert!(
        problems[0].contains("not the manifest the index names"),
        "{problems:?}"
    );
}
