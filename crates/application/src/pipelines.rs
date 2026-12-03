use blossom_domain::address::WebAddress;
use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::priority::Priority;
use blossom_domain::request::{
    Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
    Request, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{
    Activity, Output, Session, SessionIdentifier, SessionStatus, Stage, StageStatus,
};
use blossom_domain::time::EpochMilliseconds;

use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{
    CurrentStage, LiveSession, Mode, Panel, Peek, PeekEntry, SessionRow, ShownToast, ToastContent,
};
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::{Ear, NotchState, ToastIdentifier, ToastKind};

const STAGE_NAMES: [&str; 4] = ["build", "test", "package", "deploy"];

#[test]
fn a_run_advances_through_its_stages() {
    let queued = apply([
        started("run", "pipeline"),
        stages("run", [StageStatus::Pending; 4]),
    ]);
    assert_eq!(Mode::from(&queued), live(Some(current("build", 1))));
    assert_eq!(Ear::from(&queued).tiles, [service()]);
    assert_eq!(Ear::from(&queued).priority, Priority::Routine);

    let testing = after(
        queued,
        [stages(
            "run",
            [
                StageStatus::Completed,
                StageStatus::Working,
                StageStatus::Pending,
                StageStatus::Pending,
            ],
        )],
    );
    assert_eq!(Mode::from(&testing), live(Some(current("test", 2))));
    assert_eq!(testing.cue, None);
    assert!(testing.toasts.is_empty());
}

#[test]
fn live_speaks_the_stage_of_a_run_and_not_its_name() {
    let titled = apply([
        started("run", "pipeline"),
        Event::SessionTitled {
            session_identifier: identifier("run"),
            title: "CI".to_owned(),
        },
        stages("run", [StageStatus::Working; 4]),
    ]);

    assert_eq!(Mode::from(&titled), live(Some(current("build", 1))));
}

#[test]
fn a_run_that_finishes_is_done_like_an_agent() {
    let finished = apply([
        started("run", "pipeline"),
        stages("run", [StageStatus::Completed; 4]),
        updated("run", SessionStatus::Completed),
    ]);

    assert_eq!(Ear::from(&finished).priority, Priority::Done);
    assert_eq!(Mode::from(&finished), toast(ToastKind::Done, None));

    let dismissed = after(
        finished,
        [Event::IntentReceived(Intent::DismissFinishedSessions)],
    );
    assert!(dismissed.sessions.is_empty());
}

#[test]
fn a_run_that_fails_at_a_stage_names_it() {
    let failed = apply([
        started("run", "pipeline"),
        stages(
            "run",
            [
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Failed,
                StageStatus::Skipped,
            ],
        ),
        updated("run", SessionStatus::Failed),
    ]);

    assert_eq!(Ear::from(&failed).priority, Priority::Failed);
    assert_eq!(
        Mode::from(&failed),
        toast(ToastKind::Failed, Some("package"))
    );
}

#[test]
fn a_stage_that_failed_is_not_named_while_the_run_is_done() {
    let done = apply([
        started("run", "pipeline"),
        stages(
            "run",
            [
                StageStatus::Completed,
                StageStatus::Failed,
                StageStatus::Completed,
                StageStatus::Completed,
            ],
        ),
        updated("run", SessionStatus::Completed),
    ]);

    assert_eq!(Mode::from(&done), toast(ToastKind::Done, None));
}

#[test]
fn the_detail_of_a_run_lists_its_stages_and_its_page() {
    let listed = [
        StageStatus::Completed,
        StageStatus::Working,
        StageStatus::Pending,
        StageStatus::Pending,
    ];
    let page = WebAddress::parse("https://github.com/galfrevn/blossom/actions/runs/1");
    let detailed = apply([
        Event::SessionStarted(Session {
            web_address: page.clone(),
            terminal: None,
            ..session("run", "pipeline")
        }),
        stages("run", listed),
        Event::IntentReceived(Intent::RestPointer),
        Event::IntentReceived(Intent::OpenSession(identifier("run"))),
    ]);

    let Mode::Panel(Panel::Detail(detail)) = Mode::from(&detailed) else {
        panic!("detail did not open");
    };
    assert_eq!(detail.row.identifier, identifier("run"));
    assert_eq!(detail.row.stages, named(listed));
    assert_eq!(detail.web_address, page);
}

#[test]
fn a_row_of_peek_carries_the_run_its_branch_and_where_it_is() {
    let listed = [
        StageStatus::Completed,
        StageStatus::Working,
        StageStatus::Pending,
        StageStatus::Pending,
    ];
    let running = apply([
        started("run", "pipeline"),
        Event::SessionTitled {
            session_identifier: identifier("run"),
            title: "CI".to_owned(),
        },
        Event::SessionBranched {
            session_identifier: identifier("run"),
            branch: "main".to_owned(),
        },
        stages("run", listed),
        Event::SessionActed {
            session_identifier: identifier("run"),
            activity: Some(Activity {
                description: "Run the tests".to_owned(),
                progress: None,
            }),
        },
    ]);

    let row = row_of(running, "run");

    assert_eq!(row.title.as_deref(), Some("CI"));
    assert_eq!(row.branch.as_deref(), Some("main"));
    assert_eq!(row.stages, named(listed));
    assert_eq!(row.stage, Some(current("test", 2)));
    assert_eq!(row.activity, None);
}

#[test]
fn a_row_of_a_failed_run_says_where_it_stopped() {
    let failed = apply([
        started("run", "pipeline"),
        stages(
            "run",
            [
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Failed,
                StageStatus::Skipped,
            ],
        ),
        updated("run", SessionStatus::Failed),
    ]);

    let row = row_of(failed, "run");

    assert_eq!(row.priority, Priority::Failed);
    assert_eq!(row.stage, Some(current("package", 3)));
}

#[test]
fn a_row_of_a_run_that_is_done_is_at_no_stage() {
    let done = apply([
        started("run", "pipeline"),
        stages(
            "run",
            [
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Pending,
            ],
        ),
        updated("run", SessionStatus::Completed),
    ]);

    assert_eq!(row_of(done, "run").stage, None);
}

#[test]
fn a_row_of_a_run_that_waits_for_an_approval_is_at_its_stage() {
    let waiting = apply([
        started("run", "pipeline"),
        stages(
            "run",
            [
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Pending,
            ],
        ),
        Event::RequestRaised(approval("run")),
    ]);

    let row = row_of(waiting, "run");

    assert_eq!(row.priority, Priority::NeedsYou);
    assert_eq!(row.stage, Some(current("deploy", 4)));
}

#[test]
fn a_toast_says_whether_it_is_about_a_run() {
    let finished = apply([
        Event::AgentAnnounced(identity("aurora")),
        started("session", "aurora"),
        updated("session", SessionStatus::Completed),
    ]);
    let Mode::Toast(ShownToast {
        content: ToastContent::Session { is_run, .. },
        ..
    }) = Mode::from(&finished)
    else {
        panic!("no toast was shown");
    };

    assert!(!is_run);
}

#[test]
fn a_branch_names_only_a_session_the_notch_knows() {
    let running = apply([started("run", "pipeline")]);

    let branched = after(
        running.clone(),
        [Event::SessionBranched {
            session_identifier: identifier("unknown"),
            branch: "main".to_owned(),
        }],
    );

    assert_eq!(branched, running);
}

#[test]
fn stages_of_a_session_the_notch_does_not_know_change_nothing() {
    let running = apply([started("run", "pipeline")]);

    let unchanged = after(
        running.clone(),
        [stages("unknown", [StageStatus::Working; 4])],
    );

    assert_eq!(unchanged, running);
}

#[test]
fn a_run_that_waits_for_an_approval_needs_you() {
    let waiting = apply([
        started("run", "pipeline"),
        stages(
            "run",
            [
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Completed,
                StageStatus::Pending,
            ],
        ),
        Event::RequestRaised(approval("run")),
    ]);

    assert_eq!(Ear::from(&waiting).priority, Priority::NeedsYou);
    assert!(matches!(
        Mode::from(&waiting),
        Mode::Panel(Panel::Request(_))
    ));
}

#[test]
fn runs_and_agents_share_the_ear_and_its_priority() {
    let state = apply([
        Event::AgentAnnounced(identity("aurora")),
        started("session", "aurora"),
        started("run", "pipeline"),
        updated("session", SessionStatus::Completed),
        updated("run", SessionStatus::Failed),
    ]);

    let ear = Ear::from(&state);

    assert_eq!(ear.tiles, [service(), identity("aurora")]);
    assert_eq!(ear.priority, Priority::Failed);
}

#[test]
fn an_agent_that_works_is_live_before_a_run_that_worked_longer() {
    let state = apply([
        Event::AgentAnnounced(identity("aurora")),
        started("run", "pipeline"),
        stages("run", [StageStatus::Working; 4]),
        Event::SessionStarted(Session {
            since: EpochMilliseconds(5_000),
            ..session("session", "aurora")
        }),
    ]);

    let Mode::Live(live) = Mode::from(&state) else {
        panic!("nothing is live");
    };
    assert_eq!(live.agent, identity("aurora"));
    assert_eq!(live.stage, None);
    assert_eq!(live.others_working, 1);
}

#[test]
fn a_run_is_not_live_while_an_agent_waits_for_you() {
    let state = apply([
        Event::AgentAnnounced(identity("aurora")),
        started("run", "pipeline"),
        stages("run", [StageStatus::Working; 4]),
        started("session", "aurora"),
        updated("session", SessionStatus::Waiting),
        Event::SignalReceived(Signal::ToastElapsed(ToastIdentifier(1))),
    ]);

    assert_eq!(Mode::from(&state), Mode::Idle);
    assert_eq!(Ear::from(&state).priority, Priority::NeedsYou);
}

#[test]
fn a_run_is_not_live_while_a_request_of_an_agent_is_put_off() {
    let state = apply([
        Event::AgentAnnounced(identity("aurora")),
        started("run", "pipeline"),
        stages("run", [StageStatus::Working; 4]),
        started("session", "aurora"),
        Event::RequestRaised(approval("session")),
        Event::IntentReceived(Intent::PutOffRequest),
    ]);

    assert_eq!(Mode::from(&state), Mode::Idle);
}

#[test]
fn a_run_is_live_next_to_an_agent_that_finished() {
    let state = apply([
        Event::AgentAnnounced(identity("aurora")),
        started("session", "aurora"),
        updated("session", SessionStatus::Failed),
        started("run", "pipeline"),
        stages("run", [StageStatus::Working; 4]),
        Event::SignalReceived(Signal::ToastElapsed(ToastIdentifier(1))),
    ]);

    assert_eq!(Mode::from(&state), live(Some(current("build", 1))));
}

fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
    after(
        NotchState::default(),
        [Event::AgentAnnounced(service())].into_iter().chain(events),
    )
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn row_of(state: NotchState, session_identifier: &str) -> SessionRow {
    Peek::project(&state)
        .listing
        .agent_groups()
        .into_iter()
        .flat_map(|group| group.entries)
        .filter_map(|entry| match entry {
            PeekEntry::Session(row) => Some(row),
            PeekEntry::Project(_) => None,
        })
        .find(|row| row.identifier == identifier(session_identifier))
        .expect("the session has a row")
}

fn service() -> AgentIdentity {
    identity("pipeline")
}

fn identity(identifier: &str) -> AgentIdentity {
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

fn identifier(session_identifier: &str) -> SessionIdentifier {
    SessionIdentifier(session_identifier.to_owned())
}

fn started(session_identifier: &str, agent_identifier: &str) -> Event {
    Event::SessionStarted(session(session_identifier, agent_identifier))
}

fn session(session_identifier: &str, agent_identifier: &str) -> Session {
    Session {
        identifier: identifier(session_identifier),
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

fn updated(session_identifier: &str, status: SessionStatus) -> Event {
    Event::SessionUpdated {
        session_identifier: identifier(session_identifier),
        status,
        reason: None,
        at: EpochMilliseconds(0),
    }
}

fn stages(session_identifier: &str, statuses: [StageStatus; 4]) -> Event {
    Event::StagesUpdated {
        session_identifier: identifier(session_identifier),
        stages: named(statuses),
    }
}

fn named(statuses: [StageStatus; 4]) -> Vec<Stage> {
    STAGE_NAMES
        .into_iter()
        .zip(statuses)
        .map(|(name, status)| Stage {
            name: name.to_owned(),
            status,
        })
        .collect()
}

fn current(name: &str, position: usize) -> CurrentStage {
    CurrentStage {
        name: name.to_owned(),
        position,
        count: STAGE_NAMES.len(),
    }
}

fn live(stage: Option<CurrentStage>) -> Mode {
    Mode::Live(LiveSession {
        agent: service(),
        spoken_activity: None,
        progress: None,
        since: EpochMilliseconds(0),
        stage,
        others_working: 0,
    })
}

fn toast(kind: ToastKind, stage: Option<&str>) -> Mode {
    Mode::Toast(ShownToast {
        identifier: ToastIdentifier(1),
        arrival: ToastIdentifier(1),
        kind,
        hold: kind.hold(),
        is_held: false,
        content: ToastContent::Session {
            agent: service(),
            line: None,
            stage: stage.map(str::to_owned),
            is_run: true,
            worked: None,
        },
        reply: None,
    })
}

fn approval(session_identifier: &str) -> Request {
    Request {
        identifier: RequestIdentifier("approval".to_owned()),
        asked_at: EpochMilliseconds(0),
        session_identifier: identifier(session_identifier),
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read("Run deploy of release on main"),
            options: vec![PermissionOption {
                identifier: OptionIdentifier("review".to_owned()),
                name: "Review".to_owned(),
                kind: PermissionOptionKind::AllowOnce,
                takes_note: false,
            }],
            content: None,
        }),
    }
}
