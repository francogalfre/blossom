use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::*;
use crate::event::Event;
use crate::intent::Intent;
use crate::reducer::reduce;
use crate::state::NotchState;

#[test]
fn a_plugin_reaches_nothing_until_the_user_grants_it() {
    let state = with_weather(["api.example.com"], ["~/.config/weather"]);

    assert_eq!(asked_with(&state), Access::default());
    assert_eq!(state.plugins.access(&weather()), Access::default());
}

#[test]
fn a_grant_covers_one_capability_and_a_revocation_takes_it_back() {
    let state = with_weather(["api.example.com"], ["~/.config/weather"]);

    let network = reduce(state, grant(Capability::Network));
    assert_eq!(asked_with(&network), access(["api.example.com"], []));

    let both = reduce(network, grant(Capability::Files));
    assert_eq!(
        asked_with(&both),
        access(["api.example.com"], ["~/.config/weather"])
    );
    assert_eq!(
        both.plugins.settings[&weather()].granted,
        access(["api.example.com"], ["~/.config/weather"])
    );

    let files_only = reduce(both, revoke(Capability::Network));
    assert_eq!(asked_with(&files_only), access([], ["~/.config/weather"]));

    let nothing = reduce(files_only, revoke(Capability::Files));
    assert_eq!(asked_with(&nothing), Access::default());
}

#[test]
fn a_plugin_links_to_the_hosts_it_names_only_while_its_network_is_granted() {
    let linking = PluginDescription {
        contract_version: 2,
        links: BTreeSet::from(["example.com".to_owned()]),
        ..description(["api.example.com"], ["~/.config/weather"])
    };
    let state = [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        Event::PluginReported(PluginReport::Described {
            identifier: weather(),
            outcome: Ok(linking),
        }),
        manage(PluginIntent::Enable(weather())),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce);
    let links = |state: &NotchState| state.plugins.situation(&weather()).links;

    assert!(links(&state).is_empty());
    let files = reduce(state, grant(Capability::Files));
    assert!(links(&files).is_empty());
    let network = reduce(files, grant(Capability::Network));
    assert_eq!(links(&network), BTreeSet::from(["example.com".to_owned()]));
    assert_eq!(
        asked_with(&network).hosts,
        ["api.example.com".to_owned()].into()
    );
    let revoked = reduce(network, revoke(Capability::Network));
    assert!(links(&revoked).is_empty());
}

#[test]
fn a_grant_or_a_revocation_throws_away_the_thread_of_the_old_scope() {
    let state = with_weather(["api.example.com"], []);

    for event in [grant(Capability::Network), revoke(Capability::Network)] {
        let next = reduce(state.clone(), event.clone());
        assert_eq!(
            tasks(&state, &event, &next),
            [PluginTask::Unload {
                identifier: weather(),
                generation: next.plugins.generation_of(&weather()),
            }]
        );
    }
}

#[test]
fn an_answer_asked_before_a_grant_or_a_revocation_counts_for_nothing() {
    let state = with_weather(["api.example.com"], []);
    let before = state.plugins.generation_of(&weather());

    let granted = reduce(state, grant(Capability::Network));
    let after_grant = granted.plugins.generation_of(&weather());
    let revoked = reduce(granted, revoke(Capability::Network));

    assert_ne!(after_grant, before);
    assert_ne!(revoked.plugins.generation_of(&weather()), after_grant);
    let late = reduce(
        revoked,
        Event::PluginReported(PluginReport::Answered {
            identifier: weather(),
            generation: after_grant,
            question: Question::Indicator,
            outcome: Err(PluginFailure::Exhausted),
            changes: Default::default(),
        }),
    );
    let weather_plugin = late
        .plugins
        .installed
        .iter()
        .find(|plugin| plugin.identifier == weather())
        .unwrap();
    assert_eq!(weather_plugin.unavailability, None);
}

#[test]
fn a_grant_gives_only_what_the_manifest_asks_for() {
    let state = with_weather(["api.example.com"], []);

    let state = reduce(state, grant(Capability::Files));
    assert_eq!(asked_with(&state), Access::default());

    let unknown = reduce(
        state,
        manage(PluginIntent::Grant {
            plugin: PluginIdentifier("missing".to_owned()),
            capability: Capability::Network,
        }),
    );
    assert!(
        !unknown
            .plugins
            .settings
            .contains_key(&PluginIdentifier("missing".to_owned()))
    );
}

#[test]
fn a_module_that_asks_for_more_than_was_granted_gets_only_what_was() {
    let state = with_weather(["api.example.com"], []);
    let state = reduce(state, grant(Capability::Network));

    let found_again = reduce(
        state,
        Event::PluginReported(PluginReport::Found(vec![weather()])),
    );
    let greedier = reduce(
        found_again,
        described(["api.example.com", "internal.example.com"], ["~/.ssh"]),
    );

    assert_eq!(asked_with(&greedier), access(["api.example.com"], []));

    let granted_again = reduce(greedier, grant(Capability::Network));
    assert_eq!(
        asked_with(&granted_again),
        access(["api.example.com", "internal.example.com"], [])
    );
}

#[test]
fn a_grant_the_manifest_stops_asking_for_is_dropped_and_must_be_given_again() {
    let state = with_weather(["api.example.com", "internal.example.com"], ["~/.weather"]);
    let state = reduce(state, grant(Capability::Network));
    let state = reduce(state, grant(Capability::Files));

    let humbler = [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        described(["api.example.com"], []),
    ]
    .into_iter()
    .fold(state, reduce);
    assert_eq!(
        humbler.plugins.settings[&weather()].granted,
        access(["api.example.com"], [])
    );

    let asking_again = [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        described(["api.example.com", "internal.example.com"], ["~/.weather"]),
    ]
    .into_iter()
    .fold(humbler, reduce);
    assert_eq!(asked_with(&asking_again), access(["api.example.com"], []));

    let granted_again = reduce(asking_again, grant(Capability::Files));
    assert_eq!(
        asked_with(&granted_again),
        access(["api.example.com"], ["~/.weather"])
    );
}

#[test]
fn a_module_that_replaces_a_plugin_starts_with_nothing_granted() {
    let state = with_weather(["api.example.com"], ["~/.config/weather"]);
    let state = reduce(state, grant(Capability::Network));
    let state = reduce(state, grant(Capability::Files));

    let replaced = reduce(
        state,
        Event::PluginReported(PluginReport::Installed {
            identifier: weather(),
            description: description(["api.example.com"], ["~/.config/weather"]),
        }),
    );

    assert_eq!(asked_with(&replaced), Access::default());
    assert_eq!(
        replaced.plugins.settings[&weather()],
        PluginSettings {
            is_enabled: true,
            is_alerting: false,
            granted: Access::default(),
            values: Default::default(),
            credentials: Default::default(),
        }
    );
}

#[test]
fn what_was_granted_is_forgotten_with_the_plugin() {
    let state = with_weather(["api.example.com"], []);
    let state = reduce(state, grant(Capability::Network));

    let removed = reduce(state, manage(PluginIntent::Remove(weather())));
    let found_again = [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        described(["api.example.com"], []),
        manage(PluginIntent::Enable(weather())),
    ]
    .into_iter()
    .fold(removed, reduce);

    assert_eq!(asked_with(&found_again), Access::default());
}

#[test]
fn a_folder_is_read_only_once_the_user_chose_it_and_never_after_it_is_forgotten() {
    let state = with_a_folder();
    assert_eq!(asked_with(&state).folders, BTreeMap::new());

    let choose = manage(PluginIntent::ChooseFolder {
        plugin: weather(),
        folder: place(),
        path: PathBuf::from("/Users/someone/code"),
    });
    let picked = reduce(state.clone(), choose.clone());
    assert_eq!(
        tasks(&state, &choose, &picked),
        [PluginTask::Choose {
            identifier: weather(),
            generation: picked.plugins.generation_of(&weather()),
            folder: place(),
            path: PathBuf::from("/Users/someone/code"),
        }]
    );
    assert_eq!(asked_with(&picked).folders, BTreeMap::new());

    let report = chosen(&picked, Ok("~/code".to_owned()));
    let granted = reduce(picked.clone(), report.clone());
    assert_eq!(
        asked_with(&granted).folders,
        BTreeMap::from([(place(), "~/code".to_owned())])
    );
    assert_eq!(
        granted.plugins.settings[&weather()].granted.folders,
        BTreeMap::from([(place(), "~/code".to_owned())])
    );
    assert_eq!(
        tasks(&picked, &report, &granted),
        [PluginTask::Unload {
            identifier: weather(),
            generation: granted.plugins.generation_of(&weather()),
        }]
    );

    let forget = manage(PluginIntent::ForgetFolder {
        plugin: weather(),
        folder: place(),
    });
    let forgotten = reduce(granted.clone(), forget.clone());
    assert_eq!(asked_with(&forgotten).folders, BTreeMap::new());
    assert_eq!(
        tasks(&granted, &forget, &forgotten),
        [PluginTask::Unload {
            identifier: weather(),
            generation: forgotten.plugins.generation_of(&weather()),
        }]
    );
}

#[test]
fn a_folder_that_cannot_be_chosen_is_said_and_one_chosen_late_or_unasked_is_dropped() {
    let state = with_a_folder();

    let refused = reduce(state.clone(), chosen(&state, Err(FolderRefusal::WholeHome)));
    assert_eq!(
        refused.plugins.refused_folder,
        Some(RefusedFolder {
            plugin: weather(),
            folder: place(),
            refusal: FolderRefusal::WholeHome,
        })
    );
    assert_eq!(asked_with(&refused).folders, BTreeMap::new());
    let tried_again = reduce(
        refused,
        manage(PluginIntent::ChooseFolder {
            plugin: weather(),
            folder: place(),
            path: PathBuf::from("/"),
        }),
    );
    assert_eq!(tried_again.plugins.refused_folder, None);

    let late = Event::PluginReported(PluginReport::Chosen {
        identifier: weather(),
        generation: state.plugins.generation_of(&weather()) - 1,
        folder: place(),
        outcome: Ok("~/code".to_owned()),
    });
    assert_eq!(
        asked_with(&reduce(state.clone(), late)).folders,
        BTreeMap::new()
    );

    let unasked = Event::PluginReported(PluginReport::Chosen {
        identifier: weather(),
        generation: state.plugins.generation_of(&weather()),
        folder: FolderName("elsewhere".to_owned()),
        outcome: Ok("~/.ssh".to_owned()),
    });
    let unasked = reduce(state.clone(), unasked);
    assert!(
        unasked.plugins.settings[&weather()]
            .granted
            .folders
            .is_empty()
    );

    let choose_unasked = manage(PluginIntent::ChooseFolder {
        plugin: weather(),
        folder: FolderName("elsewhere".to_owned()),
        path: PathBuf::from("/Users/someone/.ssh"),
    });
    let next = reduce(state.clone(), choose_unasked.clone());
    assert_eq!(tasks(&state, &choose_unasked, &next), []);
}

#[test]
fn a_module_that_stops_asking_for_a_folder_loses_it_and_a_new_one_starts_without() {
    let state = with_a_folder();
    let state = reduce(state.clone(), chosen(&state, Ok("~/code".to_owned())));

    let found_again = reduce(
        state.clone(),
        Event::PluginReported(PluginReport::Found(vec![weather()])),
    );
    let without = reduce(found_again, described([], []));
    assert!(
        without.plugins.settings[&weather()]
            .granted
            .folders
            .is_empty()
    );

    let replaced = reduce(
        state,
        Event::PluginReported(PluginReport::Installed {
            identifier: weather(),
            description: with_folder(description([], [])),
        }),
    );
    assert!(
        replaced.plugins.settings[&weather()]
            .granted
            .folders
            .is_empty()
    );
}

#[test]
fn a_setting_the_user_changes_reaches_the_next_question_and_an_empty_one_is_the_default() {
    let state = with_a_setting();
    assert_eq!(asked_with(&state).settings, values("Lisbon"));

    let changed = reduce(state.clone(), change("city", "Porto"));
    assert_eq!(asked_with(&changed).settings, values("Porto"));
    assert_eq!(
        changed.plugins.settings[&weather()].values,
        BTreeMap::from([(city(), "Porto".to_owned())])
    );
    assert_eq!(changed.plugins.refused_setting, None);

    let reset = reduce(changed, change("city", "   "));
    assert_eq!(asked_with(&reset).settings, values("Lisbon"));
    assert!(reset.plugins.settings[&weather()].values.is_empty());
}

#[test]
fn a_setting_that_is_not_one_plain_line_or_not_declared_changes_nothing() {
    let state = with_a_setting();

    for hostile in [
        "Por\nto",
        "Por\u{202e}to",
        "Por\u{7}to",
        "Por\u{2028}to",
        &"a".repeat(257),
    ] {
        let refused = reduce(state.clone(), change("city", hostile));
        assert_eq!(
            asked_with(&refused).settings,
            values("Lisbon"),
            "{hostile:?}"
        );
        assert_eq!(
            refused.plugins.refused_setting,
            Some(RefusedSetting {
                plugin: weather(),
                key: city(),
            })
        );
    }
    let undeclared = reduce(state.clone(), change("host", "evil.example.com"));
    assert!(undeclared.plugins.settings[&weather()].values.is_empty());
    assert_eq!(undeclared.plugins.refused_setting, None);
    assert_eq!(
        asked_with(&reduce(state, change("city", "São Paulo"))).settings,
        values("São Paulo")
    );
}

#[test]
fn a_module_that_stops_declaring_a_setting_forgets_its_value() {
    let state = with_a_setting();
    let state = reduce(state, change("city", "Porto"));

    let found_again = reduce(
        state,
        Event::PluginReported(PluginReport::Found(vec![weather()])),
    );
    let without = reduce(found_again, described([], []));
    assert!(without.plugins.settings[&weather()].values.is_empty());
}

#[test]
fn granting_the_network_grants_sending_to_the_hosts_the_manifest_sends_to_then_and_no_later() {
    let mut sending = description(["api.example.com", "other.example.com"], []);
    sending.asks.sends = ["api.example.com".to_owned()].into();
    let state = [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        Event::PluginReported(PluginReport::Described {
            identifier: weather(),
            outcome: Ok(sending.clone()),
        }),
        manage(PluginIntent::Enable(weather())),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce);
    assert!(asked_with(&state).sends.is_empty());

    let granted = reduce(state, grant(Capability::Network));
    assert_eq!(
        asked_with(&granted).sends,
        BTreeSet::from(["api.example.com".to_owned()])
    );

    let mut greedier = sending;
    greedier.asks.sends = ["api.example.com".to_owned(), "other.example.com".to_owned()].into();
    let found_again = reduce(
        granted,
        Event::PluginReported(PluginReport::Found(vec![weather()])),
    );
    let described_again = reduce(
        found_again,
        Event::PluginReported(PluginReport::Described {
            identifier: weather(),
            outcome: Ok(greedier),
        }),
    );
    assert_eq!(
        asked_with(&described_again).sends,
        BTreeSet::from(["api.example.com".to_owned()])
    );

    let revoked = reduce(described_again, revoke(Capability::Network));
    assert!(asked_with(&revoked).sends.is_empty());
    assert!(
        revoked.plugins.settings[&weather()]
            .granted
            .sends
            .is_empty()
    );
}

#[test]
fn a_kept_credential_is_used_only_while_declared_and_forgotten_with_the_plugin_or_a_new_module() {
    let state = with_a_credential();
    assert!(asked_with(&state).credentials.is_empty());

    let kept = reduce(state, kept_credential(true));
    assert_eq!(
        asked_with(&kept).credentials,
        BTreeMap::from([("api.linear.app".to_owned(), CredentialKind::Authorization)])
    );

    let forget = manage(PluginIntent::ForgetCredential {
        plugin: weather(),
        host: "api.linear.app".to_owned(),
    });
    let forgotten = reduce(kept.clone(), forget.clone());
    assert!(asked_with(&forgotten).credentials.is_empty());
    let asked = tasks(&kept, &forget, &forgotten);
    assert!(asked.contains(&PluginTask::ForgetCredential {
        identifier: weather(),
        host: "api.linear.app".to_owned(),
    }));

    let found_again = reduce(
        kept.clone(),
        Event::PluginReported(PluginReport::Found(vec![weather()])),
    );
    let described_without = Event::PluginReported(PluginReport::Described {
        identifier: weather(),
        outcome: Ok(description(["api.linear.app"], [])),
    });
    let without = reduce(found_again.clone(), described_without.clone());
    assert!(without.plugins.settings[&weather()].credentials.is_empty());
    assert_eq!(
        tasks(&found_again, &described_without, &without),
        [PluginTask::ForgetCredential {
            identifier: weather(),
            host: "api.linear.app".to_owned(),
        }]
    );

    let replace = Event::PluginReported(PluginReport::Installed {
        identifier: weather(),
        description: with_credential(description(["api.linear.app"], [])),
    });
    let replaced = reduce(kept.clone(), replace.clone());
    assert!(asked_with(&replaced).credentials.is_empty());
    assert!(
        tasks(&kept, &replace, &replaced).contains(&PluginTask::ForgetCredential {
            identifier: weather(),
            host: "api.linear.app".to_owned(),
        })
    );
}

#[test]
fn sending_with_a_credential_is_a_grant_of_its_own_off_until_the_user_turns_it_on() {
    let kept = reduce(with_a_credential(), kept_credential(true));
    let network = reduce(kept, grant(Capability::Network));
    assert!(asked_with(&network).sends_with_credential.is_empty());

    let trusted = reduce(network, grant(Capability::SendingWithCredential));
    assert_eq!(
        asked_with(&trusted).sends_with_credential,
        BTreeSet::from(["api.linear.app".to_owned()])
    );
    let distrusted = reduce(trusted, revoke(Capability::SendingWithCredential));
    assert!(asked_with(&distrusted).sends_with_credential.is_empty());
    assert_eq!(
        asked_with(&distrusted).sends,
        BTreeSet::from(["api.linear.app".to_owned()])
    );
}

#[test]
fn a_credential_the_host_could_not_keep_or_the_plugin_does_not_declare_is_not_kept() {
    let refused = reduce(with_a_credential(), kept_credential(false));
    assert!(asked_with(&refused).credentials.is_empty());
    assert_eq!(
        refused.plugins.unkept_credential,
        Some(UnkeptCredential {
            plugin: weather(),
            host: "api.linear.app".to_owned(),
        })
    );
    let undeclared = reduce(
        with_a_credential(),
        Event::PluginReported(PluginReport::CredentialKept {
            identifier: weather(),
            host: "api.example.com".to_owned(),
            is_kept: true,
        }),
    );
    assert!(
        undeclared.plugins.settings[&weather()]
            .credentials
            .is_empty()
    );
}

fn with_a_credential() -> NotchState {
    [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        Event::PluginReported(PluginReport::Described {
            identifier: weather(),
            outcome: Ok(with_credential(description(["api.linear.app"], []))),
        }),
        manage(PluginIntent::Enable(weather())),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce)
}

fn with_credential(mut description: PluginDescription) -> PluginDescription {
    description.asks.sends = ["api.linear.app".to_owned()].into();
    description.asks.sends_with_credential = ["api.linear.app".to_owned()].into();
    description.credentials = vec![Credential {
        host: "api.linear.app".to_owned(),
        kind: CredentialKind::Authorization,
    }];
    description
}

fn kept_credential(is_kept: bool) -> Event {
    Event::PluginReported(PluginReport::CredentialKept {
        identifier: weather(),
        host: "api.linear.app".to_owned(),
        is_kept,
    })
}

fn with_a_setting() -> NotchState {
    let mut description = description([], []);
    description.settings = vec![Setting {
        key: city(),
        title: "City".to_owned(),
        help: None,
        default: "Lisbon".to_owned(),
    }];
    [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        Event::PluginReported(PluginReport::Described {
            identifier: weather(),
            outcome: Ok(description),
        }),
        manage(PluginIntent::Enable(weather())),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce)
}

fn change(key: &str, value: &str) -> Event {
    manage(PluginIntent::ChangeSetting {
        plugin: weather(),
        key: SettingKey(key.to_owned()),
        value: value.to_owned(),
    })
}

fn values(city: &str) -> BTreeMap<SettingKey, String> {
    BTreeMap::from([(SettingKey("city".to_owned()), city.to_owned())])
}

fn city() -> SettingKey {
    SettingKey("city".to_owned())
}

fn with_a_folder() -> NotchState {
    [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        Event::PluginReported(PluginReport::Described {
            identifier: weather(),
            outcome: Ok(with_folder(description([], []))),
        }),
        manage(PluginIntent::Enable(weather())),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce)
}

fn with_folder(mut description: PluginDescription) -> PluginDescription {
    description.folders = vec![Folder {
        name: place(),
        title: "Place".to_owned(),
    }];
    description
}

fn chosen(state: &NotchState, outcome: Result<String, FolderRefusal>) -> Event {
    Event::PluginReported(PluginReport::Chosen {
        identifier: weather(),
        generation: state.plugins.generation_of(&weather()),
        folder: place(),
        outcome,
    })
}

fn place() -> FolderName {
    FolderName("place".to_owned())
}

fn with_weather<const HOSTS: usize, const PATHS: usize>(
    hosts: [&str; HOSTS],
    paths: [&str; PATHS],
) -> NotchState {
    [
        Event::PluginReported(PluginReport::Found(vec![weather()])),
        described(hosts, paths),
        manage(PluginIntent::Enable(weather())),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce)
}

fn asked_with(state: &NotchState) -> Access {
    let event = manage(PluginIntent::RunCommand {
        plugin: weather(),
        command: CommandIdentifier("refresh".to_owned()),
    });
    let next = reduce(state.clone(), event.clone());
    let asked = tasks(state, &event, &next);
    let [PluginTask::Ask { access, .. }] = asked.as_slice() else {
        panic!("the command was not asked for");
    };
    access.clone()
}

fn described<const HOSTS: usize, const PATHS: usize>(
    hosts: [&str; HOSTS],
    paths: [&str; PATHS],
) -> Event {
    Event::PluginReported(PluginReport::Described {
        identifier: weather(),
        outcome: Ok(description(hosts, paths)),
    })
}

fn description<const HOSTS: usize, const PATHS: usize>(
    hosts: [&str; HOSTS],
    paths: [&str; PATHS],
) -> PluginDescription {
    PluginDescription {
        contract_version: 1,
        asks_for_alerts: false,
        links: Default::default(),
        display_name: "Weather".to_owned(),
        logo: None,
        digest: String::new(),
        contributions: Contributions {
            has_indicator: false,
            commands: vec![Command {
                identifier: CommandIdentifier("refresh".to_owned()),
                title: "Refresh".to_owned(),
            }],
            has_panel: false,
        },
        asks: access(hosts, paths),
        folders: Vec::new(),
        settings: Vec::new(),
        credentials: Vec::new(),
    }
}

fn access<const HOSTS: usize, const PATHS: usize>(
    hosts: [&str; HOSTS],
    paths: [&str; PATHS],
) -> Access {
    let owned = |scope: &[&str]| -> BTreeSet<String> {
        scope.iter().map(|entry| (*entry).to_owned()).collect()
    };
    Access {
        hosts: owned(&hosts),
        paths: owned(&paths),
        folders: Default::default(),
        settings: Default::default(),
        sends: Default::default(),
        sends_with_credential: Default::default(),
        credentials: Default::default(),
    }
}

fn grant(capability: Capability) -> Event {
    manage(PluginIntent::Grant {
        plugin: weather(),
        capability,
    })
}

fn revoke(capability: Capability) -> Event {
    manage(PluginIntent::Revoke {
        plugin: weather(),
        capability,
    })
}

fn manage(intent: PluginIntent) -> Event {
    Event::IntentReceived(Intent::ManagePlugin(intent))
}

fn weather() -> PluginIdentifier {
    PluginIdentifier("weather".to_owned())
}
