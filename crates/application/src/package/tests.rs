use std::path::PathBuf;
use std::sync::Arc;

use super::*;
use crate::adapter::{
    Adapter, AdapterIdentifier, AdapterStatus, AdapterSummary, Launch, StopReason, launches,
};
use crate::catalog::{
    Catalog, CatalogAdapter, CatalogFailure, CatalogHook, CatalogIntent, CatalogReport, Revocation,
    catalog_tasks,
};
use crate::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use crate::connection::{
    ConnectionIntent, ConnectionReport, ConnectionTask, Hooks, IncludedAdapter, connection_tasks,
};
use crate::event::Event;
use crate::intent::Intent;
use crate::reducer::reduce;
use crate::state::NotchState;

const CLAUDE: &str = "claude";
const SETTINGS: &str = ".claude/settings.json";

fn identifier() -> PackageIdentifier {
    PackageIdentifier(CLAUDE.to_owned())
}

fn version(minor: u64) -> PackageVersion {
    PackageVersion {
        major: 0,
        minor,
        patch: 0,
    }
}

fn tool() -> PackageTool {
    PackageTool {
        display_name: "Claude Code".to_owned(),
        program: "claude".to_owned(),
    }
}

fn adapter(minor: u64, hooks: &str) -> CatalogAdapter {
    CatalogAdapter {
        identifier: identifier(),
        version: version(minor),
        display_name: "Claude Code".to_owned(),
        description: "Shows the sessions of Claude Code.".to_owned(),
        tool: tool(),
        size: 2048,
        digest: format!("manifest {minor}"),
        hooks: vec![CatalogHook {
            target: PathBuf::from(SETTINGS),
            digest: hooks.to_owned(),
        }],
        has_passed: true,
    }
}

fn package(minor: u64, hooks: &str, origin: PackageOrigin) -> ResolvedPackage {
    ResolvedPackage {
        identifier: identifier(),
        version: version(minor),
        origin,
        display_name: "Claude Code".to_owned(),
        tool: tool(),
        digest: format!("manifest {minor}"),
        command: AdapterCommand {
            program: "/Blossom.app/Contents/Helpers/bun".to_owned(),
            arguments: vec![format!("/{minor}/main.js")],
        },
        hooks: vec![HookTemplate {
            path: PathBuf::from("/hooks/settings.json"),
            target: PathBuf::from(SETTINGS),
            digest: hooks.to_owned(),
        }],
    }
}

fn listed(adapters: Vec<CatalogAdapter>, revoked: &[&str]) -> Event {
    Event::CatalogReported(CatalogReport::Read(Ok(Catalog {
        sequence: 1,
        digest: "index".to_owned(),
        commit: "0".repeat(40),
        entries: Vec::new(),
        adapters,
        revoked: revoked
            .iter()
            .map(|digest| Revocation {
                digest: (*digest).to_owned(),
                identifier: CLAUDE.to_owned(),
                version: "0.1.0".to_owned(),
                reason: "It sent the prompts it read.".to_owned(),
            })
            .collect(),
    })))
}

fn browse() -> Event {
    Event::IntentReceived(Intent::ManageCatalog(CatalogIntent::Browse))
}

fn install() -> Event {
    Event::IntentReceived(Intent::ManageCatalog(CatalogIntent::Install(identifier())))
}

fn fetched(adapter: CatalogAdapter, outcome: Result<Arc<[PackageFile]>, CatalogFailure>) -> Event {
    Event::CatalogReported(CatalogReport::Fetched {
        adapter: Box::new(adapter),
        outcome,
    })
}

fn files() -> Arc<[PackageFile]> {
    Arc::from(vec![PackageFile {
        path: "manifest.json".to_owned(),
        content: b"{}".to_vec(),
    }])
}

fn installed(packages: Vec<ResolvedPackage>, trials: Vec<Trial>) -> Event {
    Event::PackageReported(PackageReport::Installed {
        identifier: identifier(),
        outcome: Ok(PackageListing { packages, trials }),
    })
}

fn running_claude(installed: Option<ResolvedPackage>) -> NotchState {
    let state = NotchState {
        adapters: vec![Adapter::new(
            1,
            ConfiguredAdapter {
                source: AdapterSource::Package {
                    identifier: identifier(),
                    arguments: Vec::new(),
                },
                is_enabled: true,
                acting_agents: Vec::new(),
            },
        )],
        minted_adapter_count: 1,
        packages: PackageState {
            installed: installed
                .iter()
                .map(|package| package.digest.clone())
                .collect(),
            ..PackageState::default()
        },
        ..NotchState::default()
    };
    let state = reduce(
        state,
        Event::PackageReported(PackageReport::Listed(PackageListing {
            packages: installed.into_iter().collect(),
            trials: Vec::new(),
        })),
    );
    reduce(state, connected())
}

fn connected() -> Event {
    Event::AdapterConnected {
        adapter_identifier: AdapterIdentifier("1".to_owned()),
        display_name: "Claude Code".to_owned(),
        agent_identifiers: Vec::new(),
    }
}

fn stopped(reason: StopReason) -> Event {
    Event::AdapterStopped {
        adapter_identifier: AdapterIdentifier("1".to_owned()),
        reason,
    }
}

fn after(state: &NotchState, event: Event) -> (NotchState, Vec<PackageTask>) {
    let next = reduce(state.clone(), event.clone());
    let tasks = package_tasks(state, &event, &next);
    (next, tasks)
}

fn trying(state: NotchState) -> NotchState {
    let update = adapter(2, "new hooks");
    let state = [browse(), listed(vec![update.clone()], &[]), install()]
        .into_iter()
        .fold(state, reduce);
    let tried = package(2, "new hooks", PackageOrigin::Catalog);
    let previous = package(1, "old hooks", PackageOrigin::Included);
    [
        fetched(update, Ok(files())),
        installed(
            vec![tried.clone()],
            vec![Trial::between(&tried, Some(&previous))],
        ),
    ]
    .into_iter()
    .fold(state, reduce)
}

#[test]
fn an_adapter_is_installed_only_when_it_is_newer_than_the_one_that_runs_and_not_revoked() {
    for (installed, revoked, can_be_installed) in [
        (None, &[][..], true),
        (
            Some(package(1, "hooks", PackageOrigin::Included)),
            &[][..],
            true,
        ),
        (
            Some(package(2, "hooks", PackageOrigin::Included)),
            &[][..],
            false,
        ),
        (
            Some(package(3, "hooks", PackageOrigin::Catalog)),
            &[][..],
            false,
        ),
        (None, &["manifest 2"][..], false),
    ] {
        let state = running_claude(installed.clone());
        let state = [browse(), listed(vec![adapter(2, "hooks")], &[])]
            .into_iter()
            .fold(state, reduce);
        let state = match revoked.is_empty() {
            true => state,
            false => {
                let mut state = state;
                state.plugins.revoked = vec![Revocation {
                    digest: revoked[0].to_owned(),
                    identifier: CLAUDE.to_owned(),
                    version: "0.2.0".to_owned(),
                    reason: "Withdrawn.".to_owned(),
                }];
                state
            }
        };

        let next = reduce(state.clone(), install());
        let fetches = catalog_tasks(&state, &install(), &next);

        assert_eq!(
            next.catalog.installing.is_some(),
            can_be_installed,
            "{installed:?} {revoked:?}"
        );
        assert_eq!(fetches.len(), usize::from(can_be_installed));
    }
}

#[test]
fn a_package_is_installed_only_once_the_files_of_its_entry_arrive() {
    let update = adapter(2, "hooks");
    let state = [browse(), listed(vec![update.clone()], &[]), install()]
        .into_iter()
        .fold(running_claude(None), reduce);

    let (_, tasks) = after(&state, fetched(update.clone(), Ok(files())));
    assert_eq!(
        tasks,
        [PackageTask::Install {
            adapter: Box::new(update.clone()),
            files: files(),
        }]
    );
    let mut other = update.clone();
    other.digest = "another manifest".to_owned();
    let (_, tasks) = after(&state, fetched(other, Ok(files())));
    assert_eq!(tasks, []);

    let (failed, tasks) = after(&state, fetched(update, Err(CatalogFailure::Altered)));
    assert_eq!(tasks, []);
    assert_eq!(failed.catalog.installing, None);
    assert_eq!(failed.catalog.failure, Some(CatalogFailure::Altered));
}

#[test]
fn an_update_installed_beside_the_previous_restarts_the_adapter_on_the_new_version() {
    let state = running_claude(Some(package(1, "old hooks", PackageOrigin::Included)));
    let before = state.adapters.clone();

    let state = trying(state);

    assert_eq!(state.catalog.installing, None);
    let trial = state.packages.listing.trial(&identifier()).unwrap();
    assert_eq!(
        (trial.version, trial.previous),
        (version(2), Some(version(1)))
    );
    assert!(trial.has_other_hooks);
    assert_eq!(
        launches(&before, &state.adapters),
        [
            Launch::End(AdapterIdentifier("1".to_owned())),
            Launch::Start {
                adapter_identifier: AdapterIdentifier("1".to_owned()),
                source: state.adapters[0].source.clone(),
            }
        ]
    );
}

#[test]
fn a_new_version_that_presents_itself_is_kept_and_its_other_hooks_are_flagged() {
    let state = trying(running_claude(Some(package(
        1,
        "old hooks",
        PackageOrigin::Included,
    ))));

    let (state, tasks) = after(&state, connected());

    assert_eq!(tasks, [PackageTask::Keep(identifier())]);
    assert_eq!(state.packages.listing.trial(&identifier()), None);
    assert_eq!(state.packages.changed_hooks, [identifier()]);
    assert_eq!(state.packages.failure, None);
}

#[test]
fn a_new_version_that_does_not_start_is_rolled_back_and_says_why() {
    let state = trying(running_claude(Some(package(
        1,
        "old hooks",
        PackageOrigin::Included,
    ))));

    let (state, tasks) = after(&state, stopped(StopReason::ManifestOverdue));

    assert_eq!(
        tasks,
        [PackageTask::Restore {
            identifier: identifier(),
            revoked: Vec::new()
        }]
    );
    assert_eq!(
        state.packages.failure,
        Some(PackageFailure::DidNotStart {
            identifier: identifier(),
            version: version(2),
            reason: StopReason::ManifestOverdue,
            previous: Some(version(1)),
        })
    );
    assert!(state.packages.changed_hooks.is_empty());
    let stopped_adapters = state.adapters.clone();
    let state = reduce(
        state,
        Event::PackageReported(PackageReport::Restored {
            identifier: identifier(),
            listing: PackageListing {
                packages: vec![package(1, "old hooks", PackageOrigin::Included)],
                trials: Vec::new(),
            },
        }),
    );
    assert_eq!(state.adapters[0].status, AdapterStatus::Starting);
    assert_eq!(launches(&stopped_adapters, &state.adapters).len(), 1);
}

#[test]
fn what_the_previous_launch_says_does_not_decide_the_trial() {
    let state = trying(running_claude(Some(package(
        1,
        "old hooks",
        PackageOrigin::Included,
    ))));

    let (state, tasks) = after(&state, stopped(StopReason::Exited));
    assert_eq!(
        tasks,
        [PackageTask::Restore {
            identifier: identifier(),
            revoked: Vec::new()
        }]
    );
    let (_, tasks) = after(&state, connected());
    assert_eq!(tasks, []);
}

#[test]
fn installing_a_package_no_adapter_runs_adds_one_that_starts() {
    let update = adapter(1, "hooks");
    let state = [browse(), listed(vec![update.clone()], &[]), install()]
        .into_iter()
        .fold(NotchState::default(), reduce);
    let tried = package(1, "hooks", PackageOrigin::Catalog);

    let state = [
        fetched(update, Ok(files())),
        installed(vec![tried.clone()], vec![Trial::between(&tried, None)]),
    ]
    .into_iter()
    .fold(state, reduce);

    assert_eq!(state.adapters.len(), 1);
    assert_eq!(
        state.adapters[0].source,
        AdapterSource::Package {
            identifier: identifier(),
            arguments: Vec::new()
        }
    );
    assert_eq!(state.adapters[0].status, AdapterStatus::Starting);
}

#[test]
fn a_package_the_installer_refused_says_why_and_changes_nothing() {
    let state = [browse(), listed(vec![adapter(2, "hooks")], &[]), install()]
        .into_iter()
        .fold(
            running_claude(Some(package(1, "hooks", PackageOrigin::Included))),
            reduce,
        );
    let before = state.adapters.clone();

    let state = reduce(
        state,
        Event::PackageReported(PackageReport::Installed {
            identifier: identifier(),
            outcome: Err(
                "it brings hooks for `.ssh/config` that its entry does not list".to_owned(),
            ),
        }),
    );

    assert_eq!(state.catalog.installing, None);
    assert!(matches!(
        state.packages.failure,
        Some(PackageFailure::Refused { .. })
    ));
    assert_eq!(state.adapters, before);
    assert_eq!(state.packages.listing.trials, []);
}

#[test]
fn a_revoked_adapter_stops_whether_it_came_with_blossom_or_from_the_catalog() {
    for origin in [PackageOrigin::Included, PackageOrigin::Catalog] {
        let state = running_claude(Some(package(1, "hooks", origin)));
        let before = state.adapters.clone();

        let state = [browse(), listed(Vec::new(), &["manifest 1"])]
            .into_iter()
            .fold(state, reduce);

        assert_eq!(
            state.adapters[0].status,
            AdapterStatus::Stopped(StopReason::Revoked),
            "{origin:?}"
        );
        assert_eq!(
            launches(&before, &state.adapters),
            [Launch::End(AdapterIdentifier("1".to_owned()))]
        );
        assert!(state.plugins.is_revoked("manifest 1"));
    }
}

#[test]
fn a_package_is_what_its_entry_says_or_it_is_refused() {
    let entry = adapter(2, "hooks");
    let honest = package(2, "hooks", PackageOrigin::Catalog);
    assert_eq!(entry.admits(&honest), Ok(()));

    let changes: [fn(&mut ResolvedPackage); 7] = [
        |package| package.digest = "another manifest".to_owned(),
        |package| package.identifier = PackageIdentifier("codex".to_owned()),
        |package| package.version = version(3),
        |package| package.display_name = "Claude".to_owned(),
        |package| package.tool.program = "codex".to_owned(),
        |package| {
            package.hooks.push(HookTemplate {
                path: PathBuf::from("/hooks/ssh.json"),
                target: PathBuf::from(".ssh/config"),
                digest: "keys".to_owned(),
            });
        },
        |package| package.hooks[0].digest = "other hooks".to_owned(),
    ];
    for change in changes {
        let mut hostile = honest.clone();
        change(&mut hostile);
        assert!(entry.admits(&hostile).is_err(), "{hostile:?}");
    }
    let mut fewer = honest;
    fewer.hooks.clear();
    assert!(entry.admits(&fewer).is_err());
}

#[test]
fn a_package_of_the_catalog_blossom_did_not_install_from_the_index_never_runs() {
    let included = package(1, "hooks", PackageOrigin::Included);
    let written_by_hand = package(99, "hooks", PackageOrigin::Catalog);
    let mut state = running_claude(Some(included.clone()));
    state
        .packages
        .listing
        .packages
        .push(written_by_hand.clone());

    assert_eq!(state.packages.package(&identifier()), Some(included));
    assert!(
        !state
            .package_trust()
            .installed
            .contains(&written_by_hand.digest)
    );

    state.packages.install(&written_by_hand.digest);
    assert_eq!(state.packages.package(&identifier()), Some(written_by_hand));
}

#[test]
fn the_digest_of_a_package_is_trusted_once_its_signed_entry_is_fetched_to_be_installed() {
    let update = adapter(2, "hooks");
    let state = [browse(), listed(vec![update.clone()], &[]), install()]
        .into_iter()
        .fold(running_claude(None), reduce);
    assert!(!state.packages.installed.contains(&update.digest));

    let state = reduce(state, fetched(update.clone(), Ok(files())));

    assert!(state.packages.installed.contains(&update.digest));
}

#[test]
fn hooks_changed_by_an_update_are_inspected_again_and_a_repair_forgets_the_flag() {
    let running = running_claude(Some(package(1, "old hooks", PackageOrigin::Included)));
    let update = adapter(2, "new hooks");
    let fetching = [browse(), listed(vec![update.clone()], &[]), install()]
        .into_iter()
        .fold(running, reduce);
    let fetched = reduce(fetching, fetched(update, Ok(files())));
    let tried = package(2, "new hooks", PackageOrigin::Catalog);
    let previous = package(1, "old hooks", PackageOrigin::Included);
    let arrival = installed(
        vec![tried.clone()],
        vec![Trial::between(&tried, Some(&previous))],
    );
    let trying = reduce(fetched.clone(), arrival.clone());
    assert_eq!(
        connection_tasks(&fetched, &arrival, &trying),
        [ConnectionTask::Inspect(trying.package_trust())]
    );
    let (presented, _) = after(&trying, connected());
    assert_eq!(presented.packages.changed_hooks, [identifier()]);

    let repair = Event::IntentReceived(Intent::ManageConnection(ConnectionIntent::Connect(
        IncludedAdapter::Claude,
    )));
    let repairing = reduce(presented.clone(), repair.clone());
    assert_eq!(
        connection_tasks(&presented, &repair, &repairing),
        [ConnectionTask::Connect {
            adapter: IncludedAdapter::Claude,
            arguments: Vec::new(),
            trust: presented.package_trust(),
        }]
    );
    let repaired = reduce(
        repairing,
        Event::ConnectionReported(ConnectionReport::Connected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::Complete,
        }),
    );
    assert!(repaired.packages.changed_hooks.is_empty());
}

#[test]
fn an_adapter_of_the_catalog_that_is_off_can_be_removed_and_its_package_stays_trusted() {
    let state = running_claude(Some(package(1, "hooks", PackageOrigin::Catalog)));
    let weather = PackageIdentifier("weather".to_owned());
    let state = NotchState {
        adapters: vec![Adapter::new(
            1,
            ConfiguredAdapter {
                source: AdapterSource::Package {
                    identifier: weather,
                    arguments: Vec::new(),
                },
                is_enabled: false,
                acting_agents: Vec::new(),
            },
        )],
        ..state
    };
    assert!(AdapterSummary::all(&state)[0].can_be_removed);

    let removed = reduce(
        state.clone(),
        Event::IntentReceived(Intent::RemoveAdapter(AdapterIdentifier("1".to_owned()))),
    );

    assert!(removed.adapters.is_empty());
    assert_eq!(removed.packages.installed, state.packages.installed);
}

#[test]
fn the_summary_of_an_adapter_of_a_package_names_the_version_that_runs() {
    let state = running_claude(Some(package(3, "hooks", PackageOrigin::Catalog)));

    assert_eq!(AdapterSummary::all(&state)[0].version, Some(version(3)));
}
