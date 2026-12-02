use std::path::PathBuf;

use blossom_application::adapter::StopReason as CoreStopReason;
use blossom_application::catalog::{
    self, Catalog, CatalogAdapter, CatalogHook, CatalogReport, Revocation,
};
use blossom_application::configuration::AdapterCommand;
use blossom_application::event::Event;
use blossom_application::intent::Intent;
use blossom_application::package::{
    HookTemplate, PackageFailure, PackageIdentifier, PackageListing, PackageOrigin, PackageReport,
    PackageState, PackageTool, PackageVersion, ResolvedPackage,
};
use blossom_application::reducer::reduce;
use blossom_application::state::NotchState;

use super::{AdapterCatalog, AdapterFailure};
use crate::adapter::StopReason;
use crate::catalog::CatalogIntent;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn version(minor: u64) -> PackageVersion {
    PackageVersion {
        major: 0,
        minor,
        patch: 0,
    }
}

fn tool(name: &str) -> PackageTool {
    PackageTool {
        display_name: name.to_owned(),
        program: name.to_lowercase(),
    }
}

fn package(name: &str, minor: u64, origin: PackageOrigin, hooks: &str) -> ResolvedPackage {
    ResolvedPackage {
        identifier: PackageIdentifier(name.to_lowercase()),
        version: version(minor),
        origin,
        display_name: name.to_owned(),
        tool: tool(name),
        digest: format!("{name} {minor}"),
        command: AdapterCommand {
            program: "bun".to_owned(),
            arguments: Vec::new(),
        },
        hooks: vec![HookTemplate {
            path: PathBuf::from("/hooks/settings.json"),
            target: PathBuf::from(".claude/settings.json"),
            digest: hooks.to_owned(),
        }],
    }
}

fn offered(name: &str, minor: u64, hooks: &str) -> CatalogAdapter {
    CatalogAdapter {
        identifier: PackageIdentifier(name.to_lowercase()),
        version: version(minor),
        display_name: name.to_owned(),
        description: format!("Shows the sessions of {name}."),
        tool: tool(name),
        size: 4096,
        digest: format!("{name} {minor}"),
        hooks: vec![CatalogHook {
            target: PathBuf::from(".claude/settings.json"),
            digest: hooks.to_owned(),
        }],
        has_passed: true,
    }
}

fn browsed(packages: Vec<ResolvedPackage>, adapters: Vec<CatalogAdapter>) -> NotchState {
    let installed = NotchState {
        packages: PackageState {
            installed: packages
                .iter()
                .map(|package| package.digest.clone())
                .collect(),
            ..PackageState::default()
        },
        ..NotchState::default()
    };
    [
        Event::PackageReported(PackageReport::Listed(PackageListing {
            packages,
            trials: Vec::new(),
        })),
        Event::IntentReceived(Intent::ManageCatalog(catalog::CatalogIntent::Browse)),
        Event::CatalogReported(CatalogReport::Read(Ok(Catalog {
            sequence: 1,
            digest: "index".to_owned(),
            commit: COMMIT.to_owned(),
            entries: Vec::new(),
            adapters,
            revoked: vec![Revocation {
                digest: "Codex 1".to_owned(),
                identifier: "codex".to_owned(),
                version: "0.1.0".to_owned(),
                reason: "It kept the prompts it read.".to_owned(),
            }],
        }))),
    ]
    .into_iter()
    .fold(installed, reduce)
}

#[test]
fn an_installed_adapter_shows_its_update_and_whether_the_update_brings_other_hooks() {
    let state = browsed(
        vec![
            package("Claude", 1, PackageOrigin::Included, "old hooks"),
            package("Codex", 1, PackageOrigin::Catalog, "hooks"),
        ],
        vec![
            offered("Claude", 2, "new hooks"),
            offered("Gemini", 1, "hooks"),
        ],
    );

    let adapters = AdapterCatalog::from(&state);

    let claude = &adapters.installed[0];
    assert!(claude.is_included);
    let update = claude.update.as_ref().unwrap();
    assert_eq!(
        (update.version.as_str(), update.can_be_installed),
        ("0.2.0", true)
    );
    assert_eq!(update.hooks, ["~/.claude/settings.json"]);
    assert!(claude.update_changes_hooks);
    assert_eq!(
        update.readme,
        format!("https://github.com/galfrevn/blossom/blob/{COMMIT}/adapters/claude/README.md")
    );
    let codex = &adapters.installed[1];
    assert!(codex.update.is_none());
    assert_eq!(
        codex.withdrawn.as_deref(),
        Some("It kept the prompts it read.")
    );
    assert_eq!(adapters.available.len(), 1);
    assert_eq!(adapters.available[0].display_name, "Gemini");
}

#[test]
fn an_entry_no_newer_than_the_installed_one_is_no_update() {
    let state = browsed(
        vec![package("Claude", 2, PackageOrigin::Included, "hooks")],
        vec![offered("Claude", 2, "hooks")],
    );

    let adapters = AdapterCatalog::from(&state);

    assert!(adapters.installed[0].update.is_none());
    assert!(adapters.available.is_empty());
}

#[test]
fn an_update_that_did_not_start_says_which_version_runs_again() {
    let mut state = browsed(
        vec![package("Claude", 1, PackageOrigin::Included, "hooks")],
        Vec::new(),
    );
    state.packages.failure = Some(PackageFailure::DidNotStart {
        identifier: PackageIdentifier("claude".to_owned()),
        version: version(2),
        reason: CoreStopReason::ManifestOverdue,
        previous: Some(version(1)),
    });

    let AdapterCatalog {
        failure:
            Some(AdapterFailure::DidNotStart {
                display_name,
                version,
                reason,
                previous,
            }),
        ..
    } = AdapterCatalog::from(&state)
    else {
        panic!("the failure did not reach the app");
    };
    assert_eq!(display_name, "Claude");
    assert_eq!(version, "0.2.0");
    assert!(matches!(reason, StopReason::ManifestOverdue));
    assert_eq!(previous.as_deref(), Some("0.1.0"));
}

#[test]
fn installing_names_the_package_for_the_core() {
    assert_eq!(
        catalog::CatalogIntent::from(CatalogIntent::Install {
            package_identifier: "claude".to_owned()
        }),
        catalog::CatalogIntent::Install(PackageIdentifier("claude".to_owned()))
    );
}
