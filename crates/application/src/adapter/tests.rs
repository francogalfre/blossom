use std::sync::Arc;

use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::{
    Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
    Request, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::{
    Adapter, AdapterActivity, AdapterIdentifier, AdapterOrigin, AdapterSummary, Launch, StopReason,
    launches,
};
use crate::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, Panel};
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
            identifier: identifier("1"),
            name: "Mock".to_owned(),
            command_line: "bun run mock.ts".to_owned(),
            origin: AdapterOrigin::Own,
            version: None,
            agent: Some(agent("aurora")),
            activity: AdapterActivity::Idle,
            is_on: true,
            can_be_removed: false,
            can_be_disconnected: false,
            connection: None,
            is_working: false,
            acting: Vec::new(),
        }
    );
    assert!(launches(&starting.adapters, &running.adapters).is_empty());
}

#[test]
fn a_running_adapter_counts_the_sessions_it_claimed() {
    let state = after(
        running(),
        [
            started("first", "aurora"),
            claimed("1", "first"),
            started("second", "borealis"),
            claimed("1", "second"),
            started("third", "aurora"),
            claimed("1", "unknown"),
        ],
    );

    assert_eq!(
        activities(&state)[0],
        AdapterActivity::Active { session_count: 2 }
    );
}

#[test]
fn a_manifest_or_a_claim_for_an_adapter_that_is_off_changes_nothing() {
    let state = working();

    assert_eq!(
        after(
            state.clone(),
            connected("2", "Other", &["cirrus"])
                .into_iter()
                .chain([claimed("2", "first")])
        ),
        after(state, [Event::AgentAnnounced(agent("cirrus"))])
    );
}

#[test]
fn a_session_that_left_is_nobodys_when_its_identifier_comes_back() {
    let closed = after(
        working(),
        [Event::SessionClosed(SessionIdentifier("first".to_owned()))],
    );
    assert!(closed.adapters[0].session_identifiers.is_empty());

    let reused = after(closed, [started("first", "stranger"), switch("1", false)]);

    assert_eq!(
        reused.sessions,
        [
            Arc::new(session("third", "aurora")),
            Arc::new(session("first", "stranger"))
        ]
    );
}

#[test]
fn turning_an_adapter_off_removes_its_sessions_and_cancels_their_requests() {
    let working = working();
    let switching = switch("1", false);

    let off = reduce(working.clone(), switching.clone());

    assert_eq!(off.sessions, [Arc::new(session("third", "aurora"))]);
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
        [Launch::End(identifier("1"))]
    );
}

#[test]
fn the_request_panel_of_a_session_that_leaves_with_its_adapter_closes() {
    let asking = after(
        running(),
        [
            started("first", "aurora"),
            claimed("1", "first"),
            Event::RequestRaised(request("tests", "first")),
        ],
    );
    assert!(matches!(
        Mode::from(&asking),
        Mode::Panel(Panel::Request(_))
    ));

    let off = after(asking, [switch("1", false)]);

    assert_eq!(Mode::from(&off), Mode::Idle);
    assert_eq!(off.shown_request, None);
}

#[test]
fn a_dismissed_session_still_belongs_to_its_adapter() {
    let dismissed = after(
        running(),
        [
            started("first", "aurora"),
            claimed("1", "first"),
            updated("first", SessionStatus::Completed),
            intent(Intent::DismissFinishedSessions),
        ],
    );
    assert!(dismissed.sessions.is_empty());

    let back = reduce(dismissed.clone(), updated("first", SessionStatus::Working));
    assert_eq!(
        activities(&back)[0],
        AdapterActivity::Active { session_count: 1 }
    );
    assert!(reduce(back, switch("1", false)).sessions.is_empty());

    let off = after(
        dismissed,
        [switch("1", false), updated("first", SessionStatus::Working)],
    );
    assert!(off.sessions.is_empty());
    assert!(off.dismissed_sessions.is_empty());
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
fn an_adapter_that_stops_says_why_and_keeps_its_sessions_as_they_were() {
    let working = working();

    let stopped = after(working.clone(), [stops("1", StopReason::Exited)]);

    assert_eq!(stopped.sessions, working.sessions);
    assert_eq!(
        activities(&stopped)[0],
        AdapterActivity::Stopped(StopReason::Exited)
    );
    assert!(launches(&working.adapters, &stopped.adapters).is_empty());
    assert_eq!(
        after(stopped.clone(), [stops("1", StopReason::LaunchFailed)]),
        stopped
    );
}

#[test]
fn a_stopped_adapter_stays_enabled_and_starts_again_without_its_old_sessions() {
    let stopped = after(working(), [stops("1", StopReason::IncompatibleVersion)]);
    assert!(stopped.adapters[0].configured().is_enabled);

    let restarted = after(
        stopped.clone(),
        [intent(Intent::RestartAdapter(identifier("1")))],
    );

    assert_eq!(activities(&restarted)[0], AdapterActivity::Starting);
    assert_eq!(restarted.sessions, [Arc::new(session("third", "aurora"))]);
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
fn a_stopped_adapter_that_is_turned_off_loses_its_sessions_and_ends_nothing() {
    let stopped = after(working(), [stops("1", StopReason::CommandNotFound)]);

    let off = after(stopped.clone(), [switch("1", false)]);
    let on = after(off.clone(), [switch("1", true)]);

    assert_eq!(off.sessions, [Arc::new(session("third", "aurora"))]);
    assert!(launches(&stopped.adapters, &off.adapters).is_empty());
    assert_eq!(
        launches(&off.adapters, &on.adapters),
        [start("1", "bun run mock.ts")]
    );
}

#[test]
fn an_adapter_only_takes_the_sessions_it_claimed_also_from_an_agent_it_shares() {
    let shared = after(
        working(),
        [
            add("second adapter"),
            Event::AdapterConnected {
                adapter_identifier: identifier("3"),
                display_name: "Second".to_owned(),
                agent_identifiers: vec![AgentIdentifier("aurora".to_owned())],
            },
            claimed("3", "third"),
            stops("1", StopReason::Exited),
        ],
    );
    let removal = intent(Intent::RemoveAdapter(identifier("1")));

    let removed = reduce(shared.clone(), removal.clone());

    assert_eq!(removed.sessions, [Arc::new(session("third", "aurora"))]);
    assert_eq!(removed.requests, [request("deploy", "third")]);
    assert_eq!(
        outcomes(&shared.requests, &removal, &removed),
        [(RequestIdentifier("tests".to_owned()), Outcome::Cancelled)]
    );
    assert!(removed.agents.contains(&agent("aurora")));
    assert!(!removed.agents.contains(&agent("borealis")));
    assert_eq!(
        activities(&removed),
        [
            AdapterActivity::Off,
            AdapterActivity::Active { session_count: 1 }
        ]
    );
}

#[test]
fn a_session_belongs_to_the_adapter_that_claimed_it_last() {
    let state = after(
        working(),
        [
            add("second adapter"),
            Event::AdapterConnected {
                adapter_identifier: identifier("3"),
                display_name: "Second".to_owned(),
                agent_identifiers: Vec::new(),
            },
            claimed("3", "first"),
            switch("1", false),
        ],
    );

    assert_eq!(
        state.sessions,
        [
            Arc::new(session("first", "aurora")),
            Arc::new(session("third", "aurora"))
        ]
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
fn removing_an_adapter_takes_its_sessions_and_the_agents_only_it_announced() {
    let working = working();

    let removed = after(
        working.clone(),
        [intent(Intent::RemoveAdapter(identifier("1")))],
    );

    assert_eq!(removed.sessions, [Arc::new(session("third", "aurora"))]);
    assert_eq!(removed.agents, [agent("aurora"), agent("stranger")]);
    assert_eq!(activities(&removed), [AdapterActivity::Off]);
    assert_eq!(
        launches(&working.adapters, &removed.adapters),
        [Launch::End(identifier("1"))]
    );
}

#[test]
fn an_agent_with_a_dismissed_session_stays_when_the_adapter_that_announced_it_is_removed() {
    let removed = after(
        working(),
        [
            updated("third", SessionStatus::Completed),
            Event::RequestWithdrawn(RequestIdentifier("deploy".to_owned())),
            intent(Intent::DismissFinishedSessions),
            intent(Intent::RemoveAdapter(identifier("1"))),
        ],
    );
    assert!(removed.sessions.is_empty());
    assert_eq!(removed.agents, [agent("aurora"), agent("stranger")]);

    let back = reduce(removed, updated("third", SessionStatus::Working));
    assert_eq!(back.sessions, [Arc::new(session("third", "aurora"))]);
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

fn working() -> NotchState {
    after(
        running(),
        [
            started("first", "aurora"),
            claimed("1", "first"),
            started("third", "aurora"),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "third")),
        ],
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
        source: AdapterSource::Command(AdapterCommand::parse(command_line).unwrap()),
        is_enabled: true,
        acting_agents: Vec::new(),
    }
}

fn identifier(adapter_identifier: &str) -> AdapterIdentifier {
    AdapterIdentifier(adapter_identifier.to_owned())
}

fn start(adapter_identifier: &str, command_line: &str) -> Launch {
    Launch::Start {
        adapter_identifier: identifier(adapter_identifier),
        source: AdapterSource::Command(AdapterCommand::parse(command_line).unwrap()),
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

fn claimed(adapter_identifier: &str, session_identifier: &str) -> Event {
    Event::SessionClaimed {
        adapter_identifier: identifier(adapter_identifier),
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
    }
}

fn updated(session_identifier: &str, status: SessionStatus) -> Event {
    Event::SessionUpdated {
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        status,
        reason: None,
        at: EpochMilliseconds(0),
    }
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
        title: None,
        branch: None,
        project: None,
        reason: None,
        since: EpochMilliseconds(0),
        turn_began: EpochMilliseconds(0),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        terminal: None,
        context: Vec::new(),
        given_title: None,
        running_subagents: 0,
        changes: None,
        steps: Vec::new(),
        output: Output::default(),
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
        asked_at: EpochMilliseconds(0),
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read("run the tests"),
            options: vec![PermissionOption {
                identifier: OptionIdentifier("allow".to_owned()),
                name: "Allow".to_owned(),
                kind: PermissionOptionKind::AllowOnce,
                takes_note: false,
            }],
            content: None,
        }),
    }
}
