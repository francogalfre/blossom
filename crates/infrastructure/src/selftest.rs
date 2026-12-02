use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use blossom_application::connection::IncludedAdapter;
use blossom_application::package::{PackageIdentifier, PackageOrigin};
use blossom_application::ports::AdapterPackages;
use serde::Deserialize;

use crate::bounded;
use crate::catalog::{KEYS, MARKER, is_configured};
use crate::package::{PackageFolders, RUNTIME};
use crate::plugin::script::is_engine_pinned;

const EXECUTABLE_BITS: u32 = 0o111;
const VERSION_OPTION: &str = "--version";
const RUNTIME_PATIENCE: Duration = Duration::from_secs(10);
const RUNTIME_NAME: &str = "bun@";
const REPOSITORY_PACKAGE: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../package.json"));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RepositoryPackage {
    package_manager: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelfTestFailure {
    Engine,
    Keys,
    Runtime,
    Package(String),
}

pub fn failures(application: &Path, configuration_folder: &Path) -> Vec<SelfTestFailure> {
    let mut failures = Vec::new();
    if !is_engine_pinned() {
        failures.push(SelfTestFailure::Engine);
    }
    if !are_keys_readable(&KEYS) {
        failures.push(SelfTestFailure::Keys);
    }
    if !is_the_pinned_runtime(&application.join(RUNTIME)) {
        failures.push(SelfTestFailure::Runtime);
    }
    let packages = PackageFolders::new(application, configuration_folder);
    failures.extend(
        IncludedAdapter::ALL
            .into_iter()
            .map(IncludedAdapter::name)
            .filter(|name| !is_included(&packages, name))
            .map(|name| SelfTestFailure::Package(name.to_owned())),
    );
    failures
}

fn are_keys_readable(keys: &[&str]) -> bool {
    keys.iter()
        .filter(|&&key| key != MARKER)
        .all(|key| is_configured(&[key]))
}

fn is_the_pinned_runtime(runtime: &Path) -> bool {
    let is_executable = fs::metadata(runtime).is_ok_and(|metadata| {
        metadata.is_file() && metadata.permissions().mode() & EXECUTABLE_BITS != 0
    });
    is_executable
        && pinned_runtime_version().is_some_and(|pinned| {
            bounded::output(Command::new(runtime).arg(VERSION_OPTION), RUNTIME_PATIENCE)
                .is_some_and(|version| version.trim() == pinned)
        })
}

fn pinned_runtime_version() -> Option<String> {
    serde_json::from_str::<RepositoryPackage>(REPOSITORY_PACKAGE)
        .ok()?
        .package_manager
        .strip_prefix(RUNTIME_NAME)
        .map(str::to_owned)
}

fn is_included(packages: &PackageFolders, name: &str) -> bool {
    packages
        .candidates(&PackageIdentifier(name.to_owned()))
        .iter()
        .any(|package| package.origin == PackageOrigin::Included)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::encoded;
    use crate::temporary::TemporaryFolder;

    #[test]
    fn the_marker_alone_is_a_catalog_not_set_up_and_not_a_failure() {
        assert!(are_keys_readable(&[MARKER]));
    }

    #[test]
    fn a_key_blossom_would_not_trust_fails() {
        assert!(!are_keys_readable(&[MARKER, "not-a-key"]));
        assert!(!are_keys_readable(&[&encoded(&[0; 32])]));
    }

    #[test]
    fn a_runtime_passes_only_when_it_answers_the_version_the_repository_pins() {
        let folder = TemporaryFolder::new("selftest-runtime");
        let pinned = pinned_runtime_version().unwrap();
        let runtime = folder.0.join("bun");
        for (version, is_pinned) in [(pinned.as_str(), true), ("0.0.1", false)] {
            fs::write(&runtime, format!("#!/bin/sh\necho {version}\n")).unwrap();
            fs::set_permissions(&runtime, fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(is_the_pinned_runtime(&runtime), is_pinned);
        }
        fs::set_permissions(&runtime, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!is_the_pinned_runtime(&runtime));
    }

    #[test]
    fn an_application_without_its_runtime_and_packages_fails_each_of_them() {
        let application = TemporaryFolder::new("selftest-application");
        let configuration = TemporaryFolder::new("selftest-configuration");
        let failures = failures(&application.0, &configuration.0);
        assert!(failures.contains(&SelfTestFailure::Runtime));
        for adapter in IncludedAdapter::ALL {
            assert!(failures.contains(&SelfTestFailure::Package(adapter.name().to_owned())));
        }
        assert!(!failures.contains(&SelfTestFailure::Engine));
        assert!(!failures.contains(&SelfTestFailure::Keys));
    }
}
