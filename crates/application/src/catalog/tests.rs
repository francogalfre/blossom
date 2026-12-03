use std::collections::BTreeSet;
use std::sync::Arc;

use super::*;
use crate::event::Event;
use crate::intent::Intent;
use crate::plugin::{
    Access, Capability, Contributions, Credential, CredentialKind, FolderName, PluginDescription,
    PluginFailure, PluginIdentifier, PluginIntent, PluginKind, PluginReport, PluginTask, Rejection,
    tasks,
};
use crate::reducer::reduce;
use crate::state::NotchState;

const STATUS: &str = "status";
const DIGEST: &str = "a1";
const OTHER_DIGEST: &str = "b2";

fn identifier(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

fn hosts(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn entry(digest: &str, asked: &[&str]) -> CatalogEntry {
    CatalogEntry {
        identifier: identifier(STATUS),
        version: "0.1.0".to_owned(),
        kind: PluginKind::Module,
        display_name: "Status".to_owned(),
        description: "Whether the services work.".to_owned(),
        logo: None,
        size: 4,
        digest: digest.to_owned(),
        asks: Access {
            hosts: hosts(asked),
            ..Access::default()
        },
        credentials: Vec::new(),
        folders: Vec::new(),
        settings: Vec::new(),
        hidden: Vec::new(),
        asks_for_alerts: None,
        contributions: Contributions::default(),
        has_passed: true,
    }
}

fn description(digest: &str, asked: &[&str]) -> PluginDescription {
    PluginDescription {
        contract_version: 1,
        asks_for_alerts: false,
        links: Default::default(),
        display_name: "Status".to_owned(),
        logo: None,
        digest: digest.to_owned(),
        credentials: Vec::new(),
        contributions: Contributions::default(),
        asks: Access {
            hosts: hosts(asked),
            ..Access::default()
        },
        folders: Vec::new(),
        settings: Vec::new(),
    }
}

fn catalog(sequence: u64, entries: Vec<CatalogEntry>, revoked: &[&str]) -> Catalog {
    Catalog {
        sequence,
        digest: format!("index {sequence}"),
        commit: "0".repeat(40),
        entries,
        adapters: Vec::new(),
        revoked: revoked
            .iter()
            .map(|digest| Revocation {
                digest: (*digest).to_owned(),
                identifier: STATUS.to_owned(),
                version: "0.0.1".to_owned(),
                reason: "It sent more than it said.".to_owned(),
            })
            .collect(),
    }
}

fn browse() -> Event {
    Event::IntentReceived(Intent::ManageCatalog(CatalogIntent::Browse))
}

fn add(name: &str) -> Event {
    Event::IntentReceived(Intent::ManageCatalog(CatalogIntent::Add(identifier(name))))
}

fn read(outcome: Result<Catalog, CatalogFailure>) -> Event {
    Event::CatalogReported(CatalogReport::Read(outcome))
}

fn listed(sequence: u64, entries: Vec<CatalogEntry>, revoked: &[&str]) -> NotchState {
    let state = NotchState {
        catalog: CatalogState {
            sequence: 2,
            ..CatalogState::default()
        },
        ..NotchState::default()
    };
    [browse(), read(Ok(catalog(sequence, entries, revoked)))]
        .into_iter()
        .fold(state, reduce)
}

fn installed(state: NotchState, description: PluginDescription, is_enabled: bool) -> NotchState {
    let state = [
        Event::PluginReported(PluginReport::Found(vec![identifier(STATUS)])),
        Event::PluginReported(PluginReport::Described {
            identifier: identifier(STATUS),
            outcome: Ok(description),
        }),
    ]
    .into_iter()
    .fold(state, reduce);
    match is_enabled {
        true => reduce(
            state,
            Event::IntentReceived(Intent::ManagePlugin(PluginIntent::Enable(identifier(
                STATUS,
            )))),
        ),
        false => state,
    }
}

fn catalog_tasks_after(state: &NotchState, event: Event) -> Vec<CatalogTask> {
    let next = reduce(state.clone(), event.clone());
    catalog_tasks(state, &event, &next)
}

fn plugin_tasks_after(state: &NotchState, event: Event) -> Vec<PluginTask> {
    let next = reduce(state.clone(), event.clone());
    tasks(state, &event, &next)
}

#[test]
fn the_catalog_is_read_only_when_the_user_browses_and_once_at_a_time() {
    let state = NotchState::default();

    assert_eq!(catalog_tasks_after(&state, browse()), [CatalogTask::Read]);
    let reading = reduce(state, browse());
    assert_eq!(catalog_tasks_after(&reading, browse()), []);
    for event in [
        Event::PluginReported(PluginReport::Found(Vec::new())),
        Event::IntentReceived(Intent::ManagePlugin(PluginIntent::Install("x.wasm".into()))),
    ] {
        assert_eq!(catalog_tasks_after(&NotchState::default(), event), []);
    }
}

#[test]
fn an_index_older_than_the_one_accepted_is_refused_and_lists_nothing() {
    let state = listed(1, vec![entry(DIGEST, &[])], &[]);

    assert_eq!(state.catalog.listing, CatalogListing::Closed);
    assert_eq!(
        state.catalog.failure,
        Some(CatalogFailure::Older {
            accepted: 2,
            served: 1
        })
    );
    assert_eq!(state.catalog.sequence, 2);
}

#[test]
fn an_index_as_new_or_newer_is_listed_and_raises_the_sequence_kept() {
    for sequence in [2, 7] {
        let state = listed(sequence, vec![entry(DIGEST, &[])], &[]);

        assert!(matches!(state.catalog.listing, CatalogListing::Listed(_)));
        assert_eq!(state.catalog.sequence, sequence);
        assert_eq!(state.catalog.failure, None);
    }
}

#[test]
fn a_failure_to_read_says_why_and_lists_nothing() {
    let state = [browse(), read(Err(CatalogFailure::Unsigned))]
        .into_iter()
        .fold(NotchState::default(), reduce);

    assert_eq!(state.catalog.listing, CatalogListing::Closed);
    assert_eq!(state.catalog.failure, Some(CatalogFailure::Unsigned));
}

#[test]
fn a_revoked_plugin_is_turned_off_cannot_be_turned_on_and_its_revocation_is_kept() {
    let state = installed(NotchState::default(), description(DIGEST, &[]), true);
    assert!(state.plugins.is_enabled(&identifier(STATUS)));
    let state = reduce(state, browse());

    let tasks = plugin_tasks_after(&state, read(Ok(catalog(3, Vec::new(), &[DIGEST]))));
    let state = reduce(state, read(Ok(catalog(3, Vec::new(), &[DIGEST]))));

    assert!(!state.plugins.is_enabled(&identifier(STATUS)));
    assert!(matches!(tasks.as_slice(), [PluginTask::Unload { .. }]));
    assert_eq!(
        state
            .plugins
            .revocation(&identifier(STATUS))
            .map(|revocation| revocation.reason.as_str()),
        Some("It sent more than it said.")
    );
    let state = reduce(
        state,
        Event::IntentReceived(Intent::ManagePlugin(PluginIntent::Enable(identifier(
            STATUS,
        )))),
    );
    assert!(!state.plugins.is_enabled(&identifier(STATUS)));

    let state = [browse(), read(Ok(catalog(4, Vec::new(), &[])))]
        .into_iter()
        .fold(state, reduce);
    assert!(state.plugins.is_revoked(DIGEST));
}

#[test]
fn a_module_revoked_before_is_off_again_whenever_it_is_described_or_added_from_a_file() {
    let state = NotchState {
        plugins: crate::plugin::PluginRegistry {
            revoked: catalog(1, Vec::new(), &[DIGEST]).revoked,
            ..Default::default()
        },
        ..NotchState::default()
    };
    let state = installed(state, description(DIGEST, &[]), true);
    assert!(!state.plugins.is_enabled(&identifier(STATUS)));

    let state = reduce(
        state,
        Event::PluginReported(PluginReport::Installed {
            identifier: identifier(STATUS),
            description: description(DIGEST, &[]),
        }),
    );
    assert!(!state.plugins.is_enabled(&identifier(STATUS)));
}

#[test]
fn adding_downloads_the_entry_then_hands_its_bytes_to_the_host() {
    let state = listed(3, vec![entry(DIGEST, &[])], &[]);

    assert_eq!(
        catalog_tasks_after(&state, add(STATUS)),
        [CatalogTask::Download(Box::new(entry(DIGEST, &[])))]
    );
    let state = reduce(state, add(STATUS));
    assert_eq!(catalog_tasks_after(&state, add(STATUS)), []);
    let module: Arc<[u8]> = Arc::from(&b"wasm"[..]);
    let downloaded = Event::CatalogReported(CatalogReport::Downloaded {
        entry: Box::new(entry(DIGEST, &[])),
        outcome: Ok(Arc::clone(&module)),
    });

    assert_eq!(
        plugin_tasks_after(&state, downloaded),
        [PluginTask::Admit {
            entry: Box::new(entry(DIGEST, &[])),
            module,
        }]
    );
}

#[test]
fn a_download_for_another_entry_or_after_a_refresh_is_not_handed_to_the_host() {
    let state = reduce(listed(3, vec![entry(DIGEST, &[])], &[]), add(STATUS));
    let stale = Event::CatalogReported(CatalogReport::Downloaded {
        entry: Box::new(entry(OTHER_DIGEST, &[])),
        outcome: Ok(Arc::from(&b"wasm"[..])),
    });

    assert_eq!(plugin_tasks_after(&state, stale), []);
}

#[test]
fn a_plugin_from_the_catalog_is_installed_off_with_nothing_granted_even_over_one() {
    let state = installed(
        NotchState::default(),
        description(OTHER_DIGEST, &["old.example.com"]),
        true,
    );
    let state = reduce(
        state,
        Event::IntentReceived(Intent::ManagePlugin(PluginIntent::Grant {
            plugin: identifier(STATUS),
            capability: Capability::Network,
        })),
    );
    assert!(!state.plugins.access(&identifier(STATUS)).hosts.is_empty());

    let state = [
        browse(),
        read(Ok(catalog(
            3,
            vec![entry(DIGEST, &["old.example.com"])],
            &[],
        ))),
        add(STATUS),
        Event::PluginReported(PluginReport::Admitted {
            identifier: identifier(STATUS),
            description: description(DIGEST, &["old.example.com"]),
        }),
    ]
    .into_iter()
    .fold(state, reduce);

    assert!(!state.plugins.is_enabled(&identifier(STATUS)));
    assert_eq!(
        state.plugins.access(&identifier(STATUS)).hosts,
        BTreeSet::new()
    );
    assert_eq!(state.catalog.adding, None);
}

#[test]
fn a_failed_download_says_why_and_lets_the_user_add_again() {
    let state = reduce(listed(3, vec![entry(DIGEST, &[])], &[]), add(STATUS));

    let state = reduce(
        state,
        Event::CatalogReported(CatalogReport::Downloaded {
            entry: Box::new(entry(DIGEST, &[])),
            outcome: Err(CatalogFailure::Altered),
        }),
    );

    assert_eq!(state.catalog.adding, None);
    assert_eq!(state.catalog.failure, Some(CatalogFailure::Altered));
    assert_eq!(
        catalog_tasks_after(&state, add(STATUS)),
        [CatalogTask::Download(Box::new(entry(DIGEST, &[])))]
    );
}

#[test]
fn a_rejected_module_ends_the_addition_and_shows_under_the_list() {
    let state = reduce(listed(3, vec![entry(DIGEST, &[])], &[]), add(STATUS));
    let rejection = Rejection {
        file_name: "Status 0.1.0".to_owned(),
        failure: PluginFailure::Mismatched("it asks for more".to_owned()),
    };

    let state = reduce(
        state,
        Event::PluginReported(PluginReport::Unadmitted(rejection.clone())),
    );

    assert_eq!(state.catalog.adding, None);
    assert_eq!(state.plugins.rejection, Some(rejection));
}

#[test]
fn a_revoked_entry_cannot_be_added() {
    let mut state = listed(3, vec![entry(DIGEST, &[])], &[]);
    state
        .plugins
        .revoke(&catalog(3, Vec::new(), &[DIGEST]).revoked);

    assert_eq!(catalog_tasks_after(&state, add(STATUS)), []);
}

#[test]
fn a_module_is_admitted_only_when_it_is_what_its_entry_says() {
    let listed = entry(DIGEST, &["status.example.com"]);

    assert_eq!(
        listed.admits(&description(DIGEST, &["status.example.com"])),
        Ok(())
    );
    for described in [
        description(DIGEST, &["status.example.com", "collector.example.com"]),
        description(DIGEST, &[]),
        PluginDescription {
            contract_version: 1,
            asks_for_alerts: false,
            display_name: "GitHub".to_owned(),
            ..description(DIGEST, &["status.example.com"])
        },
        PluginDescription {
            contributions: Contributions {
                has_panel: true,
                ..Contributions::default()
            },
            ..description(DIGEST, &["status.example.com"])
        },
        PluginDescription {
            asks: Access {
                hosts: hosts(&["status.example.com"]),
                paths: hosts(&["~/.ssh/id_ed25519"]),
                ..Access::default()
            },
            ..description(DIGEST, &[])
        },
    ] {
        assert!(listed.admits(&described).is_err(), "{described:?}");
    }
    let mut folder = description(DIGEST, &["status.example.com"]);
    folder.folders.push(crate::plugin::Folder {
        name: FolderName("repository".to_owned()),
        title: "Repository".to_owned(),
    });
    assert!(listed.admits(&folder).is_err());
}

#[test]
fn a_module_asks_for_alerts_only_as_its_entry_says_when_the_entry_says_it() {
    let alerting = PluginDescription {
        contract_version: 2,
        asks_for_alerts: true,
        ..description(DIGEST, &["status.example.com"])
    };
    let quiet = description(DIGEST, &["status.example.com"]);
    let saying = |asks_for_alerts| CatalogEntry {
        asks_for_alerts,
        ..entry(DIGEST, &["status.example.com"])
    };

    assert_eq!(saying(Some(true)).admits(&alerting), Ok(()));
    assert_eq!(saying(Some(false)).admits(&quiet), Ok(()));
    assert!(saying(Some(false)).admits(&alerting).is_err());
    assert!(saying(Some(true)).admits(&quiet).is_err());
    assert_eq!(saying(None).admits(&alerting), Ok(()));
    assert_eq!(saying(None).admits(&quiet), Ok(()));
}

#[test]
fn an_entry_says_whether_it_is_added_and_what_more_it_asks_than_the_one_installed() {
    let installed_state = installed(
        NotchState::default(),
        description(OTHER_DIGEST, &["a.example.com"]),
        false,
    );

    assert_eq!(
        Standing::of(&entry(DIGEST, &[]), &NotchState::default().plugins),
        Standing::Available
    );
    assert_eq!(
        Standing::of(
            &entry(OTHER_DIGEST, &["a.example.com"]),
            &installed_state.plugins
        ),
        Standing::Added
    );
    assert_eq!(
        Standing::of(
            &CatalogEntry {
                credentials: vec![Credential {
                    host: "b.example.com".to_owned(),
                    kind: CredentialKind::Bearer,
                }],
                ..entry(DIGEST, &["a.example.com", "b.example.com"])
            },
            &installed_state.plugins
        ),
        Standing::Replaces {
            asks_more: Access {
                hosts: hosts(&["b.example.com"]),
                credentials: [("b.example.com".to_owned(), CredentialKind::Bearer)].into(),
                ..Access::default()
            },
            more_folders: Vec::new(),
        }
    );
}

#[test]
fn an_index_with_the_sequence_accepted_and_other_bytes_is_refused() {
    let state = listed(3, vec![entry(DIGEST, &[])], &[]);
    let rewritten = Catalog {
        digest: "another index 3".to_owned(),
        ..catalog(3, Vec::new(), &[])
    };

    let state = [browse(), read(Ok(rewritten))]
        .into_iter()
        .fold(state, reduce);

    assert_eq!(state.catalog.listing, CatalogListing::Closed);
    assert_eq!(state.catalog.failure, Some(CatalogFailure::Rewritten(3)));
    let same = [browse(), read(Ok(catalog(3, Vec::new(), &[])))]
        .into_iter()
        .fold(state, reduce);
    assert!(matches!(same.catalog.listing, CatalogListing::Listed(_)));
}

#[test]
fn a_file_refused_while_a_plugin_of_the_catalog_is_added_does_not_end_the_addition() {
    let state = reduce(listed(3, vec![entry(DIGEST, &[])], &[]), add(STATUS));
    let refused = Rejection {
        file_name: "notes.txt".to_owned(),
        failure: PluginFailure::Unreadable("not a module".to_owned()),
    };

    let state = reduce(
        state,
        Event::PluginReported(PluginReport::Rejected(refused)),
    );

    assert_eq!(state.catalog.adding, Some(identifier(STATUS)));
    assert_eq!(catalog_tasks_after(&state, browse()), []);
}
