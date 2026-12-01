use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::{
    PermissionOption, PermissionOptionIdentifier, PermissionOptionKind, PermissionRequest, Request,
    RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

use super::{
    Adapter, AdapterActivity, AdapterIdentifier, AdapterSummary, Launch, StopReason, launches,
};
use crate::configuration::{AdapterCommand, ConfiguredAdapter};
use crate::event::Event;
use crate::intent::Intent;
use crate::outcome::{Outcome, outcomes};
use crate::reducer::reduce;
use crate::state::NotchState;

#[test]
fn a_configured_adapter_starts_unless_it_is_off() {
    let state = configured();

    assert_eq!(
        activities(&state),
        [AdapterActivity::Starting, AdapterActivity::Off]
    );
    assert_eq!(
        launches(&[], &state.adapters),
        [start("1", "bun run mock.ts")]
    );
}

#[test]
fn a_manifest_makes_a_starting_adapter_run_under_its_name() {
    let starting = configured();
    assert_eq!(AdapterSummary::all(&starting)[0].name, "bun");
    assert_eq!(AdapterSummary::all(&starting)[0].agent, None);

    let running = after(
        starting.clone(),
        connected("1", "Mock", &["aurora", "borealis"]),
    );

    assert_eq!(
        AdapterSummary::all(&running)[0],
        AdapterSummary {
            identifier: AdapterIdentifier("1".to_owned()),
            name: "Mock".to_owned(),
            command_line: "bun run mock.ts".to_owned(),
            agent: Some(agent("aurora")),
            activity: AdapterActivity::Idle,
        }
    );
    assert!(launches(&starting.adapters, &running.adapters).is_empty());
}

#[test]
fn a_running_adapter_counts_the_sessions_of_its_agents() {
    let state = after(
        running(),
        [
            started("first", "aurora"),
            started("second", "borealis"),
            started("third", "stranger"),
        ],
    );

    assert_eq!(
        activities(&state)[0],
        AdapterActivity::Active { session_count: 2 }
    );
}

#[test]
fn a_manifest_for_an_adapter_that_is_off_changes_nothing() {
    let state = configured();

    assert_eq!(
        after(state.clone(), connected("2", "Other", &["cirrus"])),
        after(state, [Event::AgentAnnounced(agent("cirrus"))])
    );
}

#[test]
fn turning_an_adapter_off_removes_its_sessions_and_cancels_their_requests() {
    let working = after(
        running(),
        [
            started("first", "aurora"),
            started("third", "stranger"),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "third")),
        ],
    );
    let switching = switch("1", false);

    let off = reduce(working.clone(), switching.clone());

    assert_eq!(off.sessions, [session("third", "stranger")]);
    assert_eq!(off.requests, [request("deploy", "third")]);
    assert_eq!(
        outcomes(&working.requests, &switching, &off),
        [(RequestIdentifier("tests".to_owned()), Outcome::Cancelled)]
    );
    assert_eq!(activities(&off)[0], AdapterActivity::Off);
    assert_eq!(AdapterSummary::all(&off)[0].name, "Mock");
    assert_eq!(AdapterSummary::all(&off)[0].agent, Some(agent("aurora")));
    assert_eq!(
        launches(&working.adapters, &off.adapters),
        [Launch::Stop(AdapterIdentifier("1".to_owned()))]
    );
}

#[test]
fn turning_an_adapter_on_starts_it_once() {
    let off = configured();

    let on = after(off.clone(), [switch("2", true)]);

    assert_eq!(activities(&on)[1], AdapterActivity::Starting);
    assert_eq!(
        launches(&off.adapters, &on.adapters),
        [start("2", "/opt/tools/other")]
    );
    assert_eq!(after(on.clone(), [switch("2", true)]), on);
    assert_eq!(after(on.clone(), [switch("unknown", true)]), on);
}

#[test]
fn an_adapter_that_stops_says_why_and_loses_its_sessions() {
    let working = after(running(), [started("first", "aurora")]);

    let stopped = after(working.clone(), [stops("1", StopReason::Exited)]);

    assert!(stopped.sessions.is_empty());
    assert_eq!(
        activities(&stopped)[0],
        AdapterActivity::Stopped(StopReason::Exited)
    );
    assert_eq!(
        launches(&working.adapters, &stopped.adapters),
        [Launch::Stop(AdapterIdentifier("1".to_owned()))]
    );
    assert_eq!(
        after(stopped.clone(), [stops("1", StopReason::LaunchFailed)]),
        stopped
    );
}

#[test]
fn a_stopped_adapter_stays_enabled_and_starts_again_when_asked() {
    let stopped = after(running(), [stops("1", StopReason::IncompatibleVersion)]);
    assert!(stopped.adapters[0].configured().is_enabled);

    let restarted = after(
        stopped.clone(),
        [intent(Intent::RestartAdapter(identifier("1")))],
    );

    assert_eq!(activities(&restarted)[0], AdapterActivity::Starting);
    assert_eq!(
        launches(&stopped.adapters, &restarted.adapters),
        [start("1", "bun run mock.ts")]
    );
    let running = running();
    assert_eq!(
        after(
            running.clone(),
            [intent(Intent::RestartAdapter(identifier("1")))]
        ),
        running
    );
}

#[test]
fn a_stopped_adapter_that_is_turned_off_and_on_starts_again() {
    let stopped = after(running(), [stops("1", StopReason::CommandNotFound)]);

    let off = after(stopped.clone(), [switch("1", false)]);
    let on = after(off.clone(), [switch("1", true)]);

    assert!(launches(&stopped.adapters, &off.adapters).is_empty());
    assert_eq!(
        launches(&off.adapters, &on.adapters),
        [start("1", "bun run mock.ts")]
    );
}

#[test]
fn adding_a_command_configures_an_adapter_and_starts_it() {
    let state = configured();

    let added = after(state.clone(), [add("  claude-adapter --verbose ")]);

    assert_eq!(
        added.adapters[2],
        Adapter::new(3, enabled("claude-adapter --verbose"))
    );
    assert_eq!(
        launches(&state.adapters, &added.adapters),
        [start("3", "claude-adapter --verbose")]
    );
}

#[test]
fn a_line_without_a_command_or_with_one_already_configured_adds_nothing() {
    let state = configured();

    for line in ["", "   ", "bun run mock.ts", "bun  run 'mock.ts'"] {
        assert_eq!(after(state.clone(), [add(line)]), state);
    }
}

#[test]
fn removing_an_adapter_takes_its_sessions_and_its_agents_with_it() {
    let working = after(
        running(),
        [started("first", "aurora"), started("third", "stranger")],
    );

    let removed = after(
        working.clone(),
        [intent(Intent::RemoveAdapter(identifier("1")))],
    );

    assert_eq!(removed.sessions, [session("third", "stranger")]);
    assert_eq!(removed.agents, [agent("stranger")]);
    assert_eq!(activities(&removed), [AdapterActivity::Off]);
    assert_eq!(
        launches(&working.adapters, &removed.adapters),
        [Launch::Stop(identifier("1"))]
    );
}

#[test]
fn an_identifier_is_never_given_twice() {
    let removed = after(
        configured(),
        [
            add("third"),
            intent(Intent::RemoveAdapter(identifier("3"))),
            add("fourth"),
        ],
    );

    assert_eq!(removed.adapters[2].identifier, identifier("4"));
}

fn configured() -> NotchState {
    NotchState {
        adapters: vec![
            Adapter::new(1, enabled("bun run mock.ts")),
            Adapter::new(
                2,
                ConfiguredAdapter {
                    is_enabled: false,
                    ..enabled("/opt/tools/other")
                },
            ),
        ],
        minted_adapter_count: 2,
        ..NotchState::default()
    }
}

fn running() -> NotchState {
    after(
        configured(),
        connected("1", "Mock", &["aurora", "borealis"])
            .into_iter()
            .chain([Event::AgentAnnounced(agent("stranger"))]),
    )
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn activities(state: &NotchState) -> Vec<AdapterActivity> {
    AdapterSummary::all(state)
        .into_iter()
        .map(|summary| summary.activity)
        .collect()
}

fn enabled(command_line: &str) -> ConfiguredAdapter {
    ConfiguredAdapter {
        command: AdapterCommand::parse(command_line).unwrap(),
        is_enabled: true,
    }
}

fn identifier(adapter_identifier: &str) -> AdapterIdentifier {
    AdapterIdentifier(adapter_identifier.to_owned())
}

fn start(adapter_identifier: &str, command_line: &str) -> Launch {
    Launch::Start {
        adapter_identifier: identifier(adapter_identifier),
        command: AdapterCommand::parse(command_line).unwrap(),
    }
}

fn connected(adapter_identifier: &str, display_name: &str, agents: &[&str]) -> Vec<Event> {
    let announced = agents
        .iter()
        .map(|&name| Event::AgentAnnounced(agent(name)));
    let connected = Event::AdapterConnected {
        adapter_identifier: identifier(adapter_identifier),
        display_name: display_name.to_owned(),
        agent_identifiers: agents
            .iter()
            .map(|&name| AgentIdentifier(name.to_owned()))
            .collect(),
    };
    announced.chain([connected]).collect()
}

fn stops(adapter_identifier: &str, reason: StopReason) -> Event {
    Event::AdapterStopped {
        adapter_identifier: identifier(adapter_identifier),
        reason,
    }
}

fn switch(adapter_identifier: &str, is_on: bool) -> Event {
    intent(Intent::SwitchAdapter {
        adapter_identifier: identifier(adapter_identifier),
        is_on,
    })
}

fn add(command_line: &str) -> Event {
    intent(Intent::AddAdapter {
        command_line: command_line.to_owned(),
    })
}

fn intent(intent: Intent) -> Event {
    Event::IntentReceived(intent)
}

fn started(identifier: &str, agent_identifier: &str) -> Event {
    Event::SessionStarted(session(identifier, agent_identifier))
}

fn session(identifier: &str, agent_identifier: &str) -> Session {
    Session {
        identifier: SessionIdentifier(identifier.to_owned()),
        agent_identifier: AgentIdentifier(agent_identifier.to_owned()),
        status: SessionStatus::Working,
    }
}

fn agent(identifier: &str) -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier(identifier.to_owned()),
        display_name: identifier.to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn request(identifier: &str, session_identifier: &str) -> Request {
    Request {
        identifier: RequestIdentifier(identifier.to_owned()),
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        kind: RequestKind::Permission(PermissionRequest {
            description: "run the tests".to_owned(),
            options: vec![PermissionOption {
                identifier: PermissionOptionIdentifier("allow".to_owned()),
                name: "Allow".to_owned(),
                kind: PermissionOptionKind::AllowOnce,
            }],
        }),
    }
}
