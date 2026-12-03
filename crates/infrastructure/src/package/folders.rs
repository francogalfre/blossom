use std::fs;
use std::path::{Path, PathBuf};

use blossom_application::package::{PackageIdentifier, PackageOrigin, ResolvedPackage};
use blossom_application::ports::AdapterPackages;

use super::manifest::PackageManifest;
use crate::plugin::naming::is_identifier;

pub(crate) const RUNTIME: &str = "Contents/Helpers/bun";
const INCLUDED: &str = "Contents/Resources/adapters";
const CATALOG: &str = "adapters";

pub struct PackageFolders {
    runtime: PathBuf,
    pub(super) included: PathBuf,
    pub(super) catalog: PathBuf,
}

impl PackageFolders {
    pub fn new(application: &Path, configuration_folder: &Path) -> Self {
        let absolute =
            |path: &Path| std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        Self {
            runtime: absolute(&application.join(RUNTIME)),
            included: absolute(&application.join(INCLUDED)),
            catalog: absolute(&configuration_folder.join(CATALOG)),
        }
    }

    pub(super) fn read(
        &self,
        folders: &Path,
        identifier: &PackageIdentifier,
        origin: PackageOrigin,
    ) -> Option<ResolvedPackage> {
        let folder = folders.join(&identifier.0);
        let is_a_folder = fs::symlink_metadata(&folder).is_ok_and(|metadata| metadata.is_dir());
        if !is_a_folder {
            return None;
        }
        PackageManifest::resolve(&folder, identifier, origin, &self.runtime)
    }
}

impl AdapterPackages for PackageFolders {
    fn candidates(&self, identifier: &PackageIdentifier) -> Vec<ResolvedPackage> {
        let has_a_runtime = fs::metadata(&self.runtime).is_ok_and(|metadata| metadata.is_file());
        if !is_identifier(&identifier.0) || !has_a_runtime {
            return Vec::new();
        }
        [
            self.read(&self.included, identifier, PackageOrigin::Included),
            self.read(&self.catalog, identifier, PackageOrigin::Catalog),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use blossom_application::package::{HookTemplate, PackageTrust, PackageVersion};
    use serde_json::json;

    use super::*;
    use crate::catalog::digest;
    use crate::package::fixture::{TEMPLATE, manifest, write_manifest, write_package};
    use crate::package::manifest::RUNTIME_OPTIONS;
    use crate::temporary::TemporaryFolder;

    const ENTRY: &[u8] = b"console.log('adapter')\n";

    struct Fixture {
        folder: TemporaryFolder,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let fixture = Self {
                folder: TemporaryFolder::new(name),
            };
            let runtime = fixture.application().join(RUNTIME);
            fs::create_dir_all(runtime.parent().unwrap()).unwrap();
            fs::write(runtime, b"").unwrap();
            fixture
        }

        fn application(&self) -> PathBuf {
            self.folder.0.join("Blossom.app")
        }

        fn configuration(&self) -> PathBuf {
            self.folder.0.join("support")
        }

        fn packages(&self) -> PackageFolders {
            PackageFolders::new(&self.application(), &self.configuration())
        }

        fn folder_of(&self, origin: PackageOrigin, identifier: &str) -> PathBuf {
            match origin {
                PackageOrigin::Included => self.application().join(INCLUDED),
                PackageOrigin::Catalog => self.configuration().join(CATALOG),
            }
            .join(identifier)
        }

        fn install(&self, origin: PackageOrigin, identifier: &str, version: &str) -> PathBuf {
            let folder = self.folder_of(origin, identifier);
            write_package(&folder, identifier, version, ENTRY);
            folder
        }
    }

    fn identifier(name: &str) -> PackageIdentifier {
        PackageIdentifier(name.to_owned())
    }

    fn resolved(fixture: &Fixture, name: &str) -> Option<(PackageOrigin, PackageVersion)> {
        let packages = fixture.packages();
        let trust = PackageTrust {
            installed: packages
                .candidates(&identifier(name))
                .into_iter()
                .map(|package| package.digest)
                .collect(),
            revoked: Vec::new(),
        };
        trusted(fixture, name, &trust)
    }

    fn trusted(
        fixture: &Fixture,
        name: &str,
        trust: &PackageTrust,
    ) -> Option<(PackageOrigin, PackageVersion)> {
        fixture
            .packages()
            .resolve(&identifier(name), trust)
            .map(|package| (package.origin, package.version))
    }

    fn version(major: u64, minor: u64, patch: u64) -> PackageVersion {
        PackageVersion {
            major,
            minor,
            patch,
        }
    }

    #[test]
    fn an_included_package_runs_its_entry_with_the_runtime_of_the_app() {
        let fixture = Fixture::new("package-included");
        let folder = fixture.install(PackageOrigin::Included, "claude", "0.1.0");

        let package = fixture
            .packages()
            .resolve(&identifier("claude"), &PackageTrust::default())
            .unwrap();

        assert_eq!(package.origin, PackageOrigin::Included);
        assert_eq!(package.version, version(0, 1, 0));
        assert_eq!(package.display_name, "Claude Code");
        assert_eq!(package.tool.program, "claude");
        assert_eq!(
            package.command.program,
            fixture.application().join(RUNTIME).to_str().unwrap()
        );
        let mut arguments = RUNTIME_OPTIONS.map(str::to_owned).to_vec();
        arguments.push(folder.join("main.js").to_str().unwrap().to_owned());
        assert_eq!(package.command.arguments, arguments);
        assert_eq!(
            package.hooks,
            [HookTemplate {
                path: folder.join("hooks/settings.json"),
                target: PathBuf::from(".claude/settings.json"),
                digest: digest(TEMPLATE),
            }]
        );
    }

    #[test]
    fn the_higher_version_wins_and_the_included_one_wins_a_tie_whatever_its_bytes() {
        let fixture = Fixture::new("package-versions");
        fixture.install(PackageOrigin::Included, "claude", "0.2.0");

        fixture.install(PackageOrigin::Catalog, "claude", "0.10.0");
        assert_eq!(
            resolved(&fixture, "claude"),
            Some((PackageOrigin::Catalog, version(0, 10, 0)))
        );

        write_package(
            &fixture.folder_of(PackageOrigin::Catalog, "claude"),
            "claude",
            "0.2.0",
            b"console.log('the same version, other bytes')\n",
        );
        assert_eq!(
            resolved(&fixture, "claude"),
            Some((PackageOrigin::Included, version(0, 2, 0)))
        );

        fixture.install(PackageOrigin::Catalog, "claude", "0.1.9");
        assert_eq!(
            resolved(&fixture, "claude"),
            Some((PackageOrigin::Included, version(0, 2, 0)))
        );
    }

    #[test]
    fn a_package_whose_files_are_not_what_its_manifest_says_is_passed_over() {
        let fixture = Fixture::new("package-changed");
        fixture.install(PackageOrigin::Included, "claude", "0.1.0");
        let catalog = fixture.install(PackageOrigin::Catalog, "claude", "9.0.0");

        fs::write(catalog.join("main.js"), b"console.log('other')\n").unwrap();
        assert_eq!(
            resolved(&fixture, "claude"),
            Some((PackageOrigin::Included, version(0, 1, 0)))
        );

        fs::write(catalog.join("main.js"), ENTRY).unwrap();
        fs::write(catalog.join("hooks/settings.json"), b"{}").unwrap();
        assert_eq!(
            resolved(&fixture, "claude"),
            Some((PackageOrigin::Included, version(0, 1, 0)))
        );
    }

    #[test]
    fn a_manifest_that_is_not_well_formed_is_no_package() {
        let fixture = Fixture::new("package-malformed");
        let folder = fixture.install(PackageOrigin::Catalog, "claude", "0.1.0");
        let changes: [(&str, serde_json::Value); 9] = [
            ("/formatVersion", json!(2)),
            ("/identifier", json!("codex")),
            ("/version", json!("1.0")),
            ("/version", json!("01.0.0")),
            ("/displayName", json!("Claude\u{202e}Code")),
            ("/entry/path", json!("other.js")),
            ("/hooks/0/path", json!("../main.js")),
            ("/hooks/0/target", json!("../.claude/settings.json")),
            ("/hooks/0/target", json!("/etc/settings.json")),
        ];
        for (pointer, value) in changes {
            let mut changed = manifest("claude", "0.1.0", ENTRY);
            *changed.pointer_mut(pointer).unwrap() = value.clone();
            write_manifest(&folder, &changed);
            assert_eq!(resolved(&fixture, "claude"), None, "{pointer} {value}");
        }
        fs::write(folder.join("manifest.json"), b"{ not json").unwrap();
        assert_eq!(resolved(&fixture, "claude"), None);
    }

    #[test]
    fn a_template_is_written_in_json_in_toml_in_yaml_or_in_typescript() {
        let fixture = Fixture::new("package-formats");
        let folder = fixture.install(PackageOrigin::Included, "claude", "0.1.0");
        for (name, resolves) in [
            ("hooks.toml", true),
            ("hooks.yaml", true),
            ("hooks.yml", false),
            ("extension.ts", true),
            ("extension.js", false),
            ("hooks.txt", false),
            ("hooks", false),
        ] {
            fs::write(folder.join("hooks").join(name), TEMPLATE).unwrap();
            let mut changed = manifest("claude", "0.1.0", ENTRY);
            *changed.pointer_mut("/hooks/0/path").unwrap() = json!(format!("hooks/{name}"));
            write_manifest(&folder, &changed);
            assert_eq!(resolved(&fixture, "claude").is_some(), resolves, "{name}");
        }
    }

    #[test]
    fn a_link_in_place_of_a_package_or_of_one_of_its_files_is_never_followed() {
        let fixture = Fixture::new("package-links");
        let elsewhere = fixture.install(PackageOrigin::Included, "codex", "0.1.0");
        fs::create_dir_all(fixture.configuration().join(CATALOG)).unwrap();
        symlink(
            &elsewhere,
            fixture.folder_of(PackageOrigin::Catalog, "claude"),
        )
        .unwrap();
        assert_eq!(resolved(&fixture, "claude"), None);

        let folder = fixture.install(PackageOrigin::Included, "claude", "0.1.0");
        fs::remove_file(folder.join("main.js")).unwrap();
        symlink(elsewhere.join("main.js"), folder.join("main.js")).unwrap();
        assert_eq!(resolved(&fixture, "claude"), None);
    }

    #[test]
    fn an_identifier_that_could_leave_the_folders_resolves_to_nothing() {
        let fixture = Fixture::new("package-identifier");
        fixture.install(PackageOrigin::Included, "claude", "0.1.0");
        for name in ["", "..", "../adapters/claude", "Claude", "claude/"] {
            assert_eq!(resolved(&fixture, name), None, "{name:?}");
        }
        assert_eq!(resolved(&fixture, "codex"), None);
    }

    #[test]
    fn a_file_that_never_ends_to_open_is_passed_over_at_once() {
        let fixture = Fixture::new("package-fifo");
        let folder = fixture.install(PackageOrigin::Catalog, "claude", "0.1.0");
        fs::remove_file(folder.join("manifest.json")).unwrap();
        let path = std::ffi::CString::new(folder.join("manifest.json").to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);

        assert_eq!(resolved(&fixture, "claude"), None);
    }

    #[test]
    fn without_the_runtime_of_the_app_no_package_resolves() {
        let fixture = Fixture::new("package-runtime");
        fixture.install(PackageOrigin::Included, "claude", "0.1.0");
        fs::remove_file(fixture.application().join(RUNTIME)).unwrap();

        assert_eq!(resolved(&fixture, "claude"), None);
    }

    #[test]
    fn a_package_of_the_catalog_runs_only_when_blossom_installed_it_from_the_index() {
        let fixture = Fixture::new("package-trusted");
        fixture.install(PackageOrigin::Included, "claude", "0.1.0");
        let catalog = fixture.install(PackageOrigin::Catalog, "claude", "0.2.0");
        let installed = fixture.packages().candidates(&identifier("claude"))[1]
            .digest
            .clone();
        let trust = PackageTrust {
            installed: vec![installed],
            revoked: Vec::new(),
        };
        assert_eq!(
            trusted(&fixture, "claude", &trust),
            Some((PackageOrigin::Catalog, version(0, 2, 0)))
        );

        fixture.install(PackageOrigin::Catalog, "claude", "99.0.0");
        assert_eq!(
            trusted(&fixture, "claude", &trust),
            Some((PackageOrigin::Included, version(0, 1, 0)))
        );

        write_package(&catalog, "claude", "0.2.0", b"console.log('changed')\n");
        assert_eq!(
            trusted(&fixture, "claude", &trust),
            Some((PackageOrigin::Included, version(0, 1, 0)))
        );
        assert_eq!(
            trusted(&fixture, "claude", &PackageTrust::default()),
            Some((PackageOrigin::Included, version(0, 1, 0)))
        );
    }
}
