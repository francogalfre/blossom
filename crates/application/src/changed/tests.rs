use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{
    ChangeKind, ChangedFile, Changes, Output, Session, SessionIdentifier, SessionStatus,
};
use blossom_domain::time::EpochMilliseconds;

use super::{ChangesRead, change_reads};
use crate::command::CommandSearch;
use crate::diagnostic::{DiagnosticContext, diagnostic};
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{CommandBar, Inbox, InboxMatter, LiveSession, Peek, SessionDetail, ShownReply};
use crate::preferences::PreferenceChange;
use crate::reducer::reduce;
use crate::state::NotchState;

const SECRET_NAME: &str = "payroll-2027.xlsx";

#[test]
fn a_turn_that_ends_asks_once_for_what_changed_since_it_began() {
    let working = apply([
        started("tests", 100),
        updated("tests", SessionStatus::Working, 200),
    ]);
    let finished = after(
        working.clone(),
        [updated("tests", SessionStatus::Completed, 900)],
    );

    assert_eq!(
        change_reads(&working, &finished),
        [ChangesRead {
            session_identifier: identifier("tests"),
            since: EpochMilliseconds(100),
        }]
    );
    let failed = after(
        finished.clone(),
        [updated("tests", SessionStatus::Failed, 950)],
    );
    assert!(change_reads(&finished, &failed).is_empty());
    let working_again = after(failed, [updated("tests", SessionStatus::Working, 1_000)]);
    let again = after(
        working_again.clone(),
        [updated("tests", SessionStatus::Completed, 2_000)],
    );
    assert_eq!(
        change_reads(&working_again, &again),
        [ChangesRead {
            session_identifier: identifier("tests"),
            since: EpochMilliseconds(1_000),
        }]
    );
}

#[test]
fn nothing_is_asked_of_an_agent_that_does_not_offer_it_or_with_the_preference_off() {
    let working = apply([started("tests", 100)]);
    let silent = after(
        NotchState::default(),
        [
            Event::AgentAnnounced(agent()),
            started("tests", 100),
            updated("tests", SessionStatus::Completed, 900),
        ],
    );
    let off = after(
        working.clone(),
        [
            preference(false),
            updated("tests", SessionStatus::Completed, 900),
        ],
    );

    assert!(change_reads(&working, &silent).is_empty());
    assert!(change_reads(&working, &off).is_empty());
}

#[test]
fn what_changed_lives_until_the_next_turn_or_the_close_of_its_session() {
    let finished = apply([
        started("tests", 100),
        updated("tests", SessionStatus::Completed, 900),
        read("tests", Some(changes())),
    ]);
    assert_eq!(changes_of(&finished), Some(changes()));

    let waiting = after(
        finished.clone(),
        [updated("tests", SessionStatus::Waiting, 1_000)],
    );
    assert_eq!(changes_of(&waiting), None);
    let working = after(
        finished.clone(),
        [updated("tests", SessionStatus::Working, 1_000)],
    );
    assert_eq!(changes_of(&working), None);
    let closed = after(finished, [Event::SessionClosed(identifier("tests"))]);
    assert!(!format!("{closed:?}").contains(SECRET_NAME));
}

#[test]
fn a_reading_that_arrives_once_the_next_turn_began_is_dropped() {
    let working_again = apply([
        started("tests", 100),
        updated("tests", SessionStatus::Completed, 900),
        updated("tests", SessionStatus::Working, 1_000),
        read("tests", Some(changes())),
    ]);

    assert_eq!(changes_of(&working_again), None);
}

#[test]
fn a_clean_tree_without_commits_or_a_failed_reading_shows_nothing() {
    let finished = apply([
        started("tests", 100),
        updated("tests", SessionStatus::Completed, 900),
        read("tests", Some(changes())),
    ]);

    let clean = after(
        finished.clone(),
        [read(
            "tests",
            Some(Changes::new(Vec::new(), 0, 0, 0, Some(0))),
        )],
    );
    let failed = after(finished, [read("tests", None)]);

    assert_eq!(changes_of(&clean), None);
    assert_eq!(changes_of(&failed), None);
}

#[test]
fn turning_the_preference_off_drops_what_every_session_changed_and_any_late_reading() {
    let finished = apply([
        started("tests", 100),
        updated("tests", SessionStatus::Completed, 900),
        read("tests", Some(changes())),
    ]);

    let off = after(finished, [preference(false)]);
    assert_eq!(changes_of(&off), None);
    let late = after(off, [read("tests", Some(changes()))]);
    assert_eq!(changes_of(&late), None);
}

#[test]
fn names_reach_detail_and_reply_and_the_inbox_only_counts_them() {
    let finished = apply([
        started("tests", 100),
        updated("tests", SessionStatus::Completed, 900),
        read("tests", Some(changes())),
    ]);

    let detail = SessionDetail::project(&finished, &identifier("tests")).expect("a detail");
    let reply = ShownReply::project(&finished, &identifier("tests")).expect("a reply");
    assert_eq!(detail.changes, Some(changes()));
    assert_eq!(reply.detail.changes, Some(changes()));
    let inbox = Inbox::project(&finished).expect("a finished session is listed");
    assert_eq!(
        inbox.rows[0].matter,
        InboxMatter::Done {
            uncommitted_files: 3,
            commits: 1,
        }
    );
    let elsewhere = format!(
        "{inbox:?} {:?} {:?} {:?} {:?}",
        Peek::project(&finished),
        CommandBar::project(&finished, &CommandSearch::default()),
        LiveSession::promoted(&finished),
        finished.toasts,
    );
    assert!(!elsewhere.contains(SECRET_NAME), "{elsewhere}");
    assert!(!diagnostic(&finished, &context()).contains(SECRET_NAME));
}

fn changes() -> Changes {
    Changes::new(
        vec![
            ChangedFile::new(
                "reducer.rs".to_owned(),
                ChangeKind::Modified,
                Some((48, 12)),
            ),
            ChangedFile::new(SECRET_NAME.to_owned(), ChangeKind::Added, None),
            ChangedFile::new("old.rs".to_owned(), ChangeKind::Deleted, Some((0, 19))),
        ],
        0,
        48,
        31,
        Some(1),
    )
}

fn changes_of(state: &NotchState) -> Option<Changes> {
    state.session(&identifier("tests"))?.changes.clone()
}

fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
    after(
        NotchState::default(),
        [
            Event::AgentAnnounced(agent()),
            Event::ChangesOffered {
                agent_identifier: AgentIdentifier("aurora".to_owned()),
            },
        ]
        .into_iter()
        .chain(events),
    )
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn preference(shows: bool) -> Event {
    Event::IntentReceived(Intent::ChangePreference(
        PreferenceChange::ShowsWhatSessionsChanged(shows),
    ))
}

fn read(session_identifier: &str, changes: Option<Changes>) -> Event {
    Event::ChangesRead {
        session_identifier: identifier(session_identifier),
        changes,
    }
}

fn identifier(session_identifier: &str) -> SessionIdentifier {
    SessionIdentifier(session_identifier.to_owned())
}

fn updated(session_identifier: &str, status: SessionStatus, at: u64) -> Event {
    Event::SessionUpdated {
        session_identifier: identifier(session_identifier),
        status,
        reason: None,
        at: EpochMilliseconds(at),
    }
}

fn started(session_identifier: &str, since: u64) -> Event {
    Event::SessionStarted(Session {
        identifier: identifier(session_identifier),
        agent_identifier: AgentIdentifier("aurora".to_owned()),
        status: SessionStatus::Working,
        title: Some("Refactor the reducer".to_owned()),
        given_title: None,
        branch: None,
        project: None,
        reason: None,
        since: EpochMilliseconds(since),
        turn_began: EpochMilliseconds(since),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        terminal: None,
        context: Vec::new(),
        running_subagents: 0,
        steps: Vec::new(),
        output: Output::default(),
        changes: None,
    })
}

fn agent() -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier("aurora".to_owned()),
        display_name: "Aurora Code".to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn context() -> DiagnosticContext {
    DiagnosticContext {
        identity: "Blossom".to_owned(),
        version: "0.1.0".to_owned(),
        commit: "072a809bf13f".to_owned(),
        system_version: "26.3.0".to_owned(),
        model: "Mac15,6".to_owned(),
    }
}
