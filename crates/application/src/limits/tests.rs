use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::{LimitWindow, LimitsReading, LimitsSource, limit_reads, next_alarm};
use crate::adapter::{Adapter, AdapterIdentifier, AdapterStatus};
use crate::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, Panel, ShownLimit, ToastContent};
use crate::preferences::{LimitThreshold, PreferenceChange};
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::{NotchState, PanelForm, ToastKind};

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;
const START: u64 = 1_000 * HOUR;
const FIVE_HOURS: u32 = 300;
const WEEK: u32 = 10_080;

#[test]
fn a_window_is_read_as_a_whole_share_of_at_most_one_hundred() {
    let read = |share| {
        LimitWindow::read("codex".to_owned(), share, FIVE_HOURS, 1)
            .map(|window| window.used_percent)
    };

    assert_eq!(read(62.4), Some(62));
    assert_eq!(read(62.5), Some(63));
    assert_eq!(read(130.0), Some(100));
    assert_eq!(read(-1.0), None);
    assert_eq!(read(f64::NAN), None);
    assert_eq!(LimitWindow::read("codex".to_owned(), 5.0, 0, 1), None);
    assert_eq!(
        LimitWindow::read("codex".to_owned(), 5.0, FIVE_HOURS, 1_796_131_800)
            .map(|window| window.resets_at),
        Some(EpochMilliseconds(1_796_131_800_000))
    );
}

#[test]
fn peek_asks_for_the_limits_of_an_agent_it_shows_and_draws_them() {
    let state = peeking(LimitsSource::Files);

    assert_eq!(next_alarm(&state), Some(EpochMilliseconds(0)));
    let asked = reduce(state.clone(), rang(START));
    assert_eq!(limit_reads(&state, &asked), [agent_identifier()]);
    assert_eq!(next_alarm(&asked), None);

    let read = reduce(
        asked,
        read_at(START, vec![window(31, WEEK, 3), window(62, FIVE_HOURS, 2)]),
    );
    let Mode::Panel(Panel::Peek(peek)) = Mode::from(&read) else {
        panic!("peek closed");
    };
    let shares: Vec<u8> = peek.listing.agent_groups()[0]
        .limits
        .iter()
        .map(|limit| limit.window.used_percent)
        .collect();
    assert_eq!(shares, [62, 31]);
    assert!(
        peek.listing.agent_groups()[0]
            .limits
            .iter()
            .all(|limit| !limit.is_past_the_threshold)
    );
}

#[test]
fn limits_are_read_at_most_once_a_minute_while_shown_and_never_while_hidden() {
    let read = reduce(
        reduce(peeking(LimitsSource::Files), rang(START)),
        read_at(START + 1_000, vec![window(10, FIVE_HOURS, 2)]),
    );

    assert_eq!(next_alarm(&read), Some(EpochMilliseconds(START + MINUTE)));
    let early = reduce(read.clone(), rang(START + MINUTE - 1));
    assert_eq!(limit_reads(&read, &early), Vec::<AgentIdentifier>::new());

    let closed = reduce(read, Event::IntentReceived(Intent::ClosePeek));
    assert_eq!(next_alarm(&closed), None);
}

#[test]
fn a_command_line_is_never_asked_while_its_preference_is_off() {
    let state = peeking(LimitsSource::Command);

    assert!(!state.preferences.asks_command_lines_for_limits);
    assert_eq!(next_alarm(&state), None);
    let rung = reduce(state.clone(), rang(START));
    assert_eq!(limit_reads(&state, &rung), Vec::<AgentIdentifier>::new());
    assert!(rung.limits.iter().all(|agent| !agent.is_reading));

    let allowed = preference(state, PreferenceChange::AsksCommandLinesForLimits(true));
    assert_eq!(next_alarm(&allowed), Some(EpochMilliseconds(0)));
    let asked = reduce(allowed.clone(), rang(START));
    assert_eq!(limit_reads(&allowed, &asked), [agent_identifier()]);

    let refused = preference(asked, PreferenceChange::AsksCommandLinesForLimits(false));
    let read = reduce(refused, read_at(START, vec![window(10, FIVE_HOURS, 2)]));
    assert_eq!(next_alarm(&read), None);
}

#[test]
fn a_failed_read_waits_five_then_fifteen_then_thirty_minutes() {
    let mut state = reduce(peeking(LimitsSource::Files), rang(START));
    let mut at = START;
    for pause in [5, 15, 30, 30] {
        state = reduce(
            state,
            Event::LimitsRead {
                agent_identifier: agent_identifier(),
                reading: LimitsReading::Failed,
                at: EpochMilliseconds(at),
            },
        );
        assert_eq!(
            next_alarm(&state),
            Some(EpochMilliseconds(at + pause * MINUTE))
        );
        at += pause * MINUTE;
        state = reduce(state, rang(at));
    }
}

#[test]
fn an_agent_whose_plan_has_no_limits_is_not_asked_until_a_session_reports() {
    let state = reduce(
        reduce(peeking(LimitsSource::Files), rang(START)),
        Event::LimitsRead {
            agent_identifier: agent_identifier(),
            reading: LimitsReading::Unavailable,
            at: EpochMilliseconds(START),
        },
    );

    assert_eq!(next_alarm(&state), None);
    let reported = reduce(state, updated(SessionStatus::Working, START + HOUR));
    assert_eq!(
        next_alarm(&reported),
        Some(EpochMilliseconds(START + MINUTE))
    );
}

#[test]
fn a_turn_that_ends_asks_in_the_background_only_while_the_warning_is_on() {
    let closed = reduce(
        reduce(
            reduce(peeking(LimitsSource::Files), rang(START)),
            read_at(START, vec![window(10, FIVE_HOURS, 2)]),
        ),
        Event::IntentReceived(Intent::ClosePeek),
    );
    let ended = reduce(
        closed.clone(),
        updated(SessionStatus::Completed, START + MINUTE),
    );
    assert_eq!(next_alarm(&ended), None);

    let warned = preference(
        closed,
        PreferenceChange::LimitThreshold(LimitThreshold::Ninety),
    );
    let ended = reduce(warned, updated(SessionStatus::Completed, START + MINUTE));
    assert_eq!(
        next_alarm(&ended),
        Some(EpochMilliseconds(START + 5 * MINUTE))
    );
    let asked = reduce(ended, rang(START + 5 * MINUTE));
    let read = reduce(
        asked,
        read_at(START + 5 * MINUTE, vec![window(10, FIVE_HOURS, 2)]),
    );
    assert_eq!(next_alarm(&read), None);
}

#[test]
fn an_agent_without_sessions_for_an_hour_is_not_asked() {
    let warned = preference(
        peeking(LimitsSource::Files),
        PreferenceChange::LimitThreshold(LimitThreshold::Ninety),
    );
    let ended = reduce(warned, updated(SessionStatus::Completed, START));
    let gone = reduce(ended, Event::SessionClosed(session_identifier()));
    let asked_at = |minutes| {
        let mut state = gone.clone();
        state.limits[0].asked_at = Some(EpochMilliseconds(START + minutes * MINUTE));
        next_alarm(&state)
    };

    assert_eq!(gone.panel, None);
    assert_eq!(asked_at(54), Some(EpochMilliseconds(START + 59 * MINUTE)));
    assert_eq!(asked_at(55), None);
}

#[test]
fn a_window_past_the_threshold_raises_one_toast_until_it_resets() {
    let warned = preference(
        reduce(
            peeking(LimitsSource::Files),
            Event::IntentReceived(Intent::ClosePeek),
        ),
        PreferenceChange::LimitThreshold(LimitThreshold::SeventyFive),
    );
    let crossed = reduce(
        warned,
        read_at(START, vec![window(80, FIVE_HOURS, 2), window(40, WEEK, 3)]),
    );

    assert_eq!(crossed.toasts.len(), 1);
    assert_eq!(crossed.toasts[0].kind, ToastKind::Limit);
    let Mode::Toast(toast) = Mode::from(&crossed) else {
        panic!("no toast");
    };
    let ToastContent::Limit { agent, limit } = toast.content else {
        panic!("the toast is not of a limit");
    };
    assert_eq!(agent.identifier, agent_identifier());
    assert_eq!(
        (limit.window.used_percent, limit.is_past_the_threshold),
        (80, true)
    );

    let again = reduce(
        crossed,
        read_at(
            START + MINUTE,
            vec![window_resetting_at(85, FIVE_HOURS, 2 * HOUR + 30_000)],
        ),
    );
    assert_eq!(again.toasts.len(), 1);

    let next = reduce(
        again,
        read_at(START + 3 * HOUR, vec![window(90, FIVE_HOURS, 6)]),
    );
    assert_eq!(next.toasts.len(), 2);
}

#[test]
fn a_toast_at_a_threshold_does_not_end_hidden_mode() {
    let hidden = preference(
        preference(
            reduce(
                peeking(LimitsSource::Files),
                Event::IntentReceived(Intent::ClosePeek),
            ),
            PreferenceChange::LimitThreshold(LimitThreshold::Fifty),
        ),
        PreferenceChange::HidesUntilNeeded(true),
    );
    let crossed = reduce(hidden, read_at(START, vec![window(80, FIVE_HOURS, 2)]));

    assert!(crossed.toasts.is_empty());
    assert_eq!(Mode::from(&crossed), Mode::Hidden);
}

#[test]
fn a_window_that_has_reset_is_not_shown() {
    let read = reduce(
        reduce(peeking(LimitsSource::Files), rang(START)),
        read_at(
            START,
            vec![window_resetting_at(90, FIVE_HOURS, 0), window(20, WEEK, 3)],
        ),
    );

    assert_eq!(
        ShownLimit::of(&read, &agent_identifier())
            .iter()
            .map(|limit| limit.window.window_minutes)
            .collect::<Vec<_>>(),
        [WEEK]
    );
}

#[test]
fn an_agent_announced_again_without_limits_is_neither_asked_nor_shown() {
    let read = reduce(
        reduce(peeking(LimitsSource::Files), rang(START)),
        read_at(START, vec![window(20, WEEK, 3)]),
    );
    let announced = reduce(read, Event::AgentAnnounced(agent()));

    assert!(ShownLimit::of(&announced, &agent_identifier()).is_empty());
    assert_eq!(next_alarm(&announced), None);
}

fn peeking(source: LimitsSource) -> NotchState {
    let mut adapter = Adapter::new(
        1,
        ConfiguredAdapter {
            source: AdapterSource::Command(AdapterCommand {
                program: "adapter".to_owned(),
                arguments: Vec::new(),
            }),
            is_enabled: true,
            acting_agents: Vec::new(),
        },
    );
    adapter.status = AdapterStatus::Running;
    adapter.agent_identifiers = vec![agent_identifier()];
    let state = NotchState {
        adapters: vec![adapter],
        ..NotchState::default()
    };
    let state = [
        Event::AgentAnnounced(agent()),
        Event::LimitsOffered {
            agent_identifier: agent_identifier(),
            source,
        },
        Event::SessionStarted(session()),
        Event::IntentReceived(Intent::OpenPeek),
    ]
    .into_iter()
    .fold(state, reduce);
    assert_eq!(state.panel, Some(PanelForm::Peek));
    assert_eq!(
        state.adapters[0].identifier,
        AdapterIdentifier("1".to_owned())
    );
    state
}

fn preference(state: NotchState, change: PreferenceChange) -> NotchState {
    reduce(
        state,
        Event::IntentReceived(Intent::ChangePreference(change)),
    )
}

fn rang(at: u64) -> Event {
    Event::SignalReceived(Signal::AlarmRang {
        at: EpochMilliseconds(at),
    })
}

fn read_at(at: u64, windows: Vec<LimitWindow>) -> Event {
    Event::LimitsRead {
        agent_identifier: agent_identifier(),
        reading: LimitsReading::Read(windows),
        at: EpochMilliseconds(at),
    }
}

fn updated(status: SessionStatus, at: u64) -> Event {
    Event::SessionUpdated {
        session_identifier: session_identifier(),
        status,
        reason: None,
        at: EpochMilliseconds(at),
    }
}

fn window(used_percent: u8, window_minutes: u32, hours_after_start: u64) -> LimitWindow {
    window_resetting_at(used_percent, window_minutes, hours_after_start * HOUR)
}

fn window_resetting_at(used_percent: u8, window_minutes: u32, after_start: u64) -> LimitWindow {
    LimitWindow {
        bucket: "codex".to_owned(),
        used_percent,
        window_minutes,
        resets_at: EpochMilliseconds(START + after_start),
    }
}

fn agent_identifier() -> AgentIdentifier {
    AgentIdentifier("1/codex".to_owned())
}

fn session_identifier() -> SessionIdentifier {
    SessionIdentifier("1/first".to_owned())
}

fn agent() -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: agent_identifier(),
        display_name: "Codex".to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn session() -> Session {
    Session {
        identifier: session_identifier(),
        agent_identifier: agent_identifier(),
        status: SessionStatus::Working,
        title: None,
        branch: None,
        project: None,
        reason: None,
        since: EpochMilliseconds(START),
        turn_began: EpochMilliseconds(START),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        context: Vec::new(),
        given_title: None,
        running_subagents: 0,
        changes: None,
        steps: Vec::new(),
        output: Output::default(),
        terminal: None,
    }
}
