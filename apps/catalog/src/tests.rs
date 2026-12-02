use std::fs;
use std::io::Cursor;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use blossom_application::plugin::PluginKind;
use blossom_harness::TemporaryFolder;
use blossom_infrastructure::catalog::MARKER;

use crate::assembly::assemble;
use crate::building::{Built, write};
use crate::fixture::{adapter, entry};
use crate::layout::Layout;
use crate::packaging::Packaged;
use crate::secrecy::generate;
use crate::signing::sign;
use crate::verifying::verify;
use blossom_protocol::catalog::{CatalogEntry, CatalogKind};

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
        fs::write(root.join("vercel.json"), "{}\n").unwrap();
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

fn signed(repository: &Repository, key: &Path, public: &str) -> Result<u64, Vec<String>> {
    let mut typed = Cursor::new(b"1\n".to_vec());
    let mut shown = Vec::new();
    sign(&repository.layout(), key, &[public], &mut typed, &mut shown)
}

#[test]
fn a_folder_signed_with_a_trusted_key_is_verified_and_recorded() {
    let repository = Repository::new("catalog-signed");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    let mut shown = Vec::new();

    let sequence = sign(
        &repository.layout(),
        &key,
        &[&public],
        &mut Cursor::new(b"1\n".to_vec()),
        &mut shown,
    )
    .unwrap();

    assert_eq!(sequence, 1);
    let shown = String::from_utf8(shown).unwrap();
    assert!(shown.contains("Adds status 0.1.0."), "{shown}");
    assert_eq!(verify(&repository.layout(), &[&public]), Ok(1));
    let layout = repository.layout();
    assert_eq!(
        fs::read(layout.published_index()).unwrap(),
        fs::read(layout.index()).unwrap()
    );
    assert_eq!(
        fs::read(layout.published_signature()).unwrap(),
        fs::read(layout.signature()).unwrap()
    );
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

    assert_eq!(signed(&repository, &key, &public), Ok(1));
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
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key, &public).unwrap();

    let problems = verify(&repository.layout(), &[MARKER]).unwrap_err();

    assert!(problems[0].contains("marker"), "{problems:?}");
    let mut shown = Vec::new();
    let refused = sign(
        &repository.layout(),
        &key,
        &[MARKER],
        &mut Cursor::new(b"1\n".to_vec()),
        &mut shown,
    )
    .unwrap_err();
    assert!(refused[0].contains("not one Blossom trusts"), "{refused:?}");
}

#[test]
fn a_module_changed_after_signing_is_refused() {
    let repository = Repository::new("catalog-changed");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key, &public).unwrap();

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
    signed(&repository, &key, &public).unwrap();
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
    let (key, public) = repository.key("blossom.key");
    let (_, other) = repository.key("other.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key, &public).unwrap();

    let problems = verify(&repository.layout(), &[&other]).unwrap_err();

    assert!(problems[0].contains("signature"), "{problems:?}");
}

#[test]
fn an_index_older_than_the_last_published_is_refused() {
    let repository = Repository::new("catalog-older");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key, &public).unwrap();
    let layout = repository.layout();
    let first_index = fs::read(layout.index()).unwrap();
    let first_signature = fs::read(layout.signature()).unwrap();
    repository.build(&[&public], &[("status", "0.2.0", b"status two")]);
    let mut shown = Vec::new();
    sign(
        &layout,
        &key,
        &[&public],
        &mut Cursor::new(b"2\n".to_vec()),
        &mut shown,
    )
    .unwrap();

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
fn a_record_rolled_back_in_the_repository_signs_nothing() {
    let repository = Repository::new("catalog-rolled");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    signed(&repository, &key, &public).unwrap();
    let layout = repository.layout();
    let first_index = fs::read(layout.published_index()).unwrap();
    let first_signature = fs::read(layout.published_signature()).unwrap();
    repository.build(&[&public], &[("status", "0.2.0", b"status two")]);
    let mut shown = Vec::new();
    sign(
        &layout,
        &key,
        &[&public],
        &mut Cursor::new(b"2\n".to_vec()),
        &mut shown,
    )
    .unwrap();

    fs::write(layout.published_index(), first_index).unwrap();
    fs::write(layout.published_signature(), first_signature).unwrap();
    repository.build(&[&public], &[("status", "0.1.0", b"status")]);
    let refused = sign(
        &layout,
        &key,
        &[&public],
        &mut Cursor::new(b"2\n".to_vec()),
        &mut shown,
    )
    .unwrap_err();

    assert!(
        refused[0].contains("not the last index signed"),
        "{refused:?}"
    );
    assert!(!layout.signature().exists());
}

#[test]
fn nothing_is_signed_unless_the_maintainer_types_the_sequence() {
    let repository = Repository::new("catalog-typed");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);
    let mut shown = Vec::new();

    for typed in ["", "yes\n", "2\n"] {
        let refused = sign(
            &repository.layout(),
            &key,
            &[&public],
            &mut Cursor::new(typed.as_bytes().to_vec()),
            &mut shown,
        );
        assert!(refused.is_err(), "{typed:?}");
    }
    assert!(!repository.layout().signature().exists());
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
fn a_key_others_can_read_or_kept_in_the_repository_signs_nothing() {
    let repository = Repository::new("catalog-exposed");
    let (key, public) = repository.key("blossom.key");
    repository.build(&[], &[("status", "0.1.0", b"status")]);

    fs::set_permissions(&key, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(signed(&repository, &key, &public).unwrap_err()[0].contains("chmod 600"));

    fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).unwrap();
    let inside = repository.folder.path().join("blossom.key");
    fs::copy(&key, &inside).unwrap();
    fs::set_permissions(&inside, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(
        signed(&repository, &inside, &public).unwrap_err()[0].contains("inside the repository")
    );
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
    let mut shown = Vec::new();

    let sequence = sign(
        &layout,
        &key,
        &[&public],
        &mut Cursor::new(b"1\n".to_vec()),
        &mut shown,
    );

    assert_eq!(sequence, Ok(1));
    let shown = String::from_utf8(shown).unwrap();
    assert!(
        shown.contains("Adds the adapter claude 0.1.0, for Claude Code, which runs as the user"),
        "{shown}"
    );
    assert!(
        shown.contains("installs hooks into ~/.claude/settings.json"),
        "{shown}"
    );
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
    signed(&repository, &key, &public).unwrap();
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
