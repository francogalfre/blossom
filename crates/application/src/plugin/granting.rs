use std::collections::BTreeSet;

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
            granted: Access::default(),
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
        display_name: "Weather".to_owned(),
        logo: None,
        contributions: Contributions {
            has_indicator: false,
            commands: vec![Command {
                identifier: CommandIdentifier("refresh".to_owned()),
                title: "Refresh".to_owned(),
            }],
            has_panel: false,
        },
        asks: access(hosts, paths),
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
