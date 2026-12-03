use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{
    Output, PlanEntry, Session, SessionIdentifier, SessionStatus, Step, StepStatus,
};
use blossom_domain::time::EpochMilliseconds;

use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Peek, PeekEntry, SessionDetail, SessionRow};
use crate::reducer::reduce;
use crate::state::NotchState;

#[test]
fn a_working_row_shows_its_subagents_until_they_end() {
    let running = apply([started("session"), counted("session", 3)]);
    assert_eq!(row_of(&running).subagents, Some(3));

    let ended = after(running, [counted("session", 0)]);
    assert_eq!(row_of(&ended).subagents, None);
}

#[test]
fn a_row_that_does_not_work_hides_its_subagents_and_shows_them_when_it_works_again() {
    let done = apply([
        started("session"),
        counted("session", 2),
        updated("session", SessionStatus::Completed),
    ]);
    assert_eq!(row_of(&done).subagents, None);

    let waiting = after(done, [updated("session", SessionStatus::Waiting)]);
    assert_eq!(row_of(&waiting).subagents, None);

    let working = after(waiting, [updated("session", SessionStatus::Working)]);
    assert_eq!(row_of(&working).subagents, Some(2));
}

#[test]
fn detail_shows_the_context_the_steps_and_the_output_of_its_session() {
    let state = apply([
        started("session"),
        changed("session", &["blossom", "macos/detail"]),
        planned(
            "session",
            &[
                ("Read", StepStatus::Completed),
                ("Test", StepStatus::Working),
            ],
            5,
        ),
        printed("session", "running 62 tests\nok"),
    ]);
    let detail = detail_of(&state);

    assert_eq!(detail.context, ["blossom", "macos/detail"]);
    assert_eq!(
        detail.steps,
        [
            step("Read", StepStatus::Completed, None, Some(5)),
            step("Test", StepStatus::Working, Some(5), None),
        ]
    );
    assert_eq!(detail.output, ["running 62 tests", "ok"]);
}

#[test]
fn a_new_turn_forgets_the_steps_and_the_output_and_keeps_the_context_and_the_subagents() {
    let finished = apply([
        started("session"),
        changed("session", &["blossom"]),
        counted("session", 1),
        planned("session", &[("Read", StepStatus::Completed)], 1),
        printed("session", "done\n"),
        updated("session", SessionStatus::Failed),
    ]);
    let read = detail_of(&finished);
    assert_eq!(read.steps.len(), 1);
    assert_eq!(read.output, ["done"]);

    let new_turn = after(finished, [updated("session", SessionStatus::Working)]);
    let detail = detail_of(&new_turn);

    assert!(detail.steps.is_empty());
    assert!(detail.output.is_empty());
    assert_eq!(detail.context, ["blossom"]);
    assert_eq!(detail.row.subagents, Some(1));
}

#[test]
fn waiting_for_the_user_does_not_end_the_turn() {
    let state = apply([
        started("session"),
        planned("session", &[("Ask", StepStatus::Working)], 1),
        printed("session", "which one?\n"),
        updated("session", SessionStatus::Completed),
        updated("session", SessionStatus::Waiting),
        updated("session", SessionStatus::Working),
    ]);
    let detail = detail_of(&state);

    assert_eq!(detail.steps.len(), 1);
    assert_eq!(detail.output, ["which one?"]);
}

#[test]
fn the_carriage_return_held_at_the_end_of_a_turn_does_not_reach_the_next() {
    let state = apply([
        started("session"),
        printed("session", "50%\r"),
        updated("session", SessionStatus::Completed),
        updated("session", SessionStatus::Working),
        printed("session", "\nnext\n"),
    ]);

    assert_eq!(detail_of(&state).output, ["next"]);
}

#[test]
fn a_session_started_again_forgets_all_of_it() {
    let state = apply([
        started("session"),
        changed("session", &["blossom"]),
        counted("session", 1),
        planned("session", &[("Read", StepStatus::Working)], 1),
        printed("session", "line\n"),
        started("session"),
    ]);
    let detail = detail_of(&state);

    assert!(detail.context.is_empty());
    assert!(detail.steps.is_empty());
    assert!(detail.output.is_empty());
    assert_eq!(detail.row.subagents, None);
}

#[test]
fn a_dismissed_session_keeps_receiving_and_shows_it_when_it_comes_back() {
    let dismissed = apply([
        started("session"),
        updated("session", SessionStatus::Completed),
        Event::IntentReceived(Intent::DismissFinishedSessions),
        changed("session", &["blossom"]),
        counted("session", 2),
    ]);
    assert!(dismissed.sessions.is_empty());

    let back = after(
        dismissed,
        [
            updated("session", SessionStatus::Working),
            planned("session", &[("Read", StepStatus::Working)], 3),
            printed("session", "back\n"),
        ],
    );
    let detail = detail_of(&back);

    assert_eq!(detail.context, ["blossom"]);
    assert_eq!(detail.row.subagents, Some(2));
    assert_eq!(
        detail.steps,
        [step("Read", StepStatus::Working, Some(3), None)]
    );
    assert_eq!(detail.output, ["back"]);
}

fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
    after(
        NotchState::default(),
        [Event::AgentAnnounced(identity())]
            .into_iter()
            .chain(events),
    )
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn row_of(state: &NotchState) -> SessionRow {
    Peek::project(state)
        .listing
        .agent_groups()
        .into_iter()
        .flat_map(|group| group.entries)
        .filter_map(|entry| match entry {
            PeekEntry::Session(row) => Some(row),
            PeekEntry::Project(_) => None,
        })
        .find(|row| row.identifier == identifier("session"))
        .expect("the session has a row")
}

fn detail_of(state: &NotchState) -> SessionDetail {
    SessionDetail::project(state, &identifier("session")).expect("the session has a detail")
}

fn identity() -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier("aurora".to_owned()),
        display_name: "Aurora".to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn identifier(session_identifier: &str) -> SessionIdentifier {
    SessionIdentifier(session_identifier.to_owned())
}

fn started(session_identifier: &str) -> Event {
    Event::SessionStarted(Session {
        identifier: identifier(session_identifier),
        agent_identifier: AgentIdentifier("aurora".to_owned()),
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
    })
}

fn updated(session_identifier: &str, status: SessionStatus) -> Event {
    Event::SessionUpdated {
        session_identifier: identifier(session_identifier),
        status,
        reason: None,
        at: EpochMilliseconds(0),
    }
}

fn counted(session_identifier: &str, running: u32) -> Event {
    Event::SubagentsCounted {
        session_identifier: identifier(session_identifier),
        running,
    }
}

fn changed(session_identifier: &str, context: &[&str]) -> Event {
    Event::SessionContextChanged {
        session_identifier: identifier(session_identifier),
        context: context.iter().map(|label| (*label).to_owned()).collect(),
    }
}

fn planned(session_identifier: &str, entries: &[(&str, StepStatus)], at: u64) -> Event {
    Event::SessionPlanned {
        session_identifier: identifier(session_identifier),
        entries: entries
            .iter()
            .map(|(content, status)| PlanEntry {
                content: (*content).to_owned(),
                status: *status,
            })
            .collect(),
        at: EpochMilliseconds(at),
    }
}

fn printed(session_identifier: &str, text: &str) -> Event {
    Event::SessionPrinted {
        session_identifier: identifier(session_identifier),
        text: text.to_owned(),
        is_cut: false,
    }
}

fn step(content: &str, status: StepStatus, began_at: Option<u64>, ended_at: Option<u64>) -> Step {
    Step {
        content: content.to_owned(),
        status,
        began_at: began_at.map(EpochMilliseconds),
        ended_at: ended_at.map(EpochMilliseconds),
    }
}
