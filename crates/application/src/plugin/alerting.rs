use std::collections::BTreeMap;

use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::{
    Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
    Request, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::*;
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, ToastContent};
use crate::preferences::PreferenceChange;
use crate::reducer::reduce;
use crate::state::{Cue, NotchState, ToastKind};

const NOW: u64 = 1_764_583_200;
const KEPT: &str = "{\"segment\":\"focus\"}";

#[test]
fn only_a_plugin_that_asks_for_alerts_is_granted_them_and_its_alarm_waits_for_the_grant() {
    let (state, _) = alarmed(with_focus(), NOW + 60);
    assert!(!state.plugins.is_alerting(&named("focus")));
    assert_eq!(state.plugins.records[&named("focus")].alarm, Some(NOW + 60));

    let (granted, armed) = step(state, grant("focus"));
    assert!(granted.plugins.is_alerting(&named("focus")));
    assert!(armed.contains(&PluginTask::Arm {
        identifier: named("focus"),
        at: Some(NOW + 60),
    }));
    let (unasked, _) = step(granted.clone(), grant("quiet"));
    assert!(!unasked.plugins.is_alerting(&named("quiet")));

    let (revoked, disarmed) = step(granted, revoke("focus"));
    assert!(!revoked.plugins.is_alerting(&named("focus")));
    assert!(disarmed.contains(&PluginTask::Arm {
        identifier: named("focus"),
        at: None,
    }));
}

#[test]
fn a_due_alarm_wakes_the_plugin_once_and_its_alert_becomes_a_toast_of_the_plugin() {
    let (state, _) = alarmed(alerting(), NOW + 60);
    let (stale, nothing) = step(state.clone(), due(NOW + 30, NOW + 30));
    assert_eq!(nothing, []);
    assert_eq!(stale, state);

    let (woken, asked) = step(state, due(NOW + 60, NOW + 61));
    assert_eq!(asked, [ask(&woken, Question::Wake), disarmed()]);
    assert!(!woken.plugins.records.contains_key(&named("focus")));

    let (alerted, _) = woke(woken, Some("Focus is over"));
    let Mode::Toast(toast) = Mode::from(&alerted) else {
        panic!("no toast is shown");
    };
    assert_eq!(toast.kind, ToastKind::Alert);
    assert_eq!(
        toast.content,
        ToastContent::Alert {
            plugin: named("focus"),
            display_name: "Focus".to_owned(),
            logo: None,
            alert: Alert {
                title: "Focus is over".to_owned(),
                detail: Some("Take 5 minutes.".to_owned()),
            },
        }
    );
    assert_eq!(
        alerted.cue,
        Some(Cue {
            number: 1,
            kind: ToastKind::Alert,
        })
    );
    assert_eq!(
        alerted.cue.and_then(|cue| cue.sound(&alerted.preferences)),
        None
    );
    let (sounding, _) = step(
        alerted,
        Event::IntentReceived(Intent::ChangePreference(PreferenceChange::PlaysDoneSound(
            true,
        ))),
    );
    assert_eq!(
        sounding
            .cue
            .and_then(|cue| cue.sound(&sounding.preferences)),
        Some(ToastKind::Alert)
    );
}

#[test]
fn a_plugin_without_its_alerts_is_never_woken_and_never_alerts() {
    let (state, _) = alarmed(with_focus(), NOW + 60);

    let (unwoken, asked) = step(state, due(NOW + 60, NOW + 60));
    assert_eq!(asked, []);

    let (said, _) = woke(unwoken, Some("Claude Code needs you"));
    assert!(said.toasts.is_empty());
    assert_eq!(said.cue, None);
}

#[test]
fn a_plugin_alerts_six_times_an_hour_at_most_and_wakes_twelve() {
    let mut state = alerting();
    let mut alerts = 0;
    for turn in 0..WAKES_PER_HOUR as u64 {
        let moment = NOW + turn * 120;
        (state, _) = alarmed(state, moment);
        let asked;
        (state, asked) = step(state, due(moment, moment));
        assert_eq!(asked, [ask(&state, Question::Wake), disarmed()], "{turn}");
        (state, _) = woke(state, Some("Again"));
        alerts += state.toasts.len();
        state.toasts.clear();
    }
    assert_eq!(alerts, ALERTS_PER_HOUR);

    let late = NOW + 3_000;
    (state, _) = alarmed(state, late);
    let (postponed, rearmed) = step(state, due(late, late));
    assert_eq!(
        rearmed,
        [PluginTask::Arm {
            identifier: named("focus"),
            at: Some(NOW + AN_HOUR),
        }]
    );
    assert_eq!(postponed.plugins.waking(&named("focus")), None);
}

#[test]
fn an_alert_waits_behind_a_request_and_is_dropped_while_the_notch_hides() {
    let (asking, _) = step(alerting(), Event::RequestRaised(request()));
    let (asking, _) = alarmed(asking, NOW + 60);
    let (asking, _) = step(asking, due(NOW + 60, NOW + 60));
    let (waiting, _) = woke(asking, Some("Focus is over"));
    assert!(matches!(Mode::from(&waiting), Mode::Panel(_)));
    assert_eq!(waiting.toasts.len(), 1);
    let (shown, _) = step(
        waiting,
        Event::RequestWithdrawn(RequestIdentifier("request".to_owned())),
    );
    assert!(matches!(Mode::from(&shown), Mode::Toast(_)));

    let (hiding, _) = step(
        alerting(),
        Event::IntentReceived(Intent::ChangePreference(
            PreferenceChange::HidesUntilNeeded(true),
        )),
    );
    let (hiding, _) = alarmed(hiding, NOW + 60);
    let (hiding, _) = step(hiding, due(NOW + 60, NOW + 60));
    let (hidden, _) = woke(hiding, Some("Focus is over"));
    assert!(hidden.toasts.is_empty());
    assert_eq!(Mode::from(&hidden), Mode::Hidden);
}

#[test]
fn what_a_plugin_keeps_reaches_its_next_question_and_goes_with_it() {
    let changes = Changes {
        alarm: None,
        kept: Some(KEPT.to_owned()),
    };
    let event = answered(&alerting(), started(), Ok(Answer::Command(None)), changes);
    let (kept, _) = step(alerting(), event);
    assert_eq!(
        kept.plugins.situation(&named("focus")),
        Situation {
            contract_version: 2,
            is_alerting: true,
            kept: KEPT.to_owned(),
            links: Default::default(),
        }
    );

    let failing = Changes {
        alarm: Some(AlarmChange::Set(NOW + 60)),
        kept: Some(String::new()),
    };
    let event = answered(
        &kept,
        Question::Indicator,
        Err(PluginFailure::Exhausted),
        failing,
    );
    let (failed, _) = step(kept.clone(), event);
    assert_eq!(failed.plugins.records, kept.plugins.records);

    let (removed, _) = step(kept, manage(PluginIntent::Remove(named("focus"))));
    assert!(removed.plugins.records.is_empty());
}

#[test]
fn an_alarm_kept_from_before_a_restart_is_armed_once_its_plugin_is_described() {
    let records = BTreeMap::from([(
        named("focus"),
        PluginRecord {
            alarm: Some(NOW - 600),
            kept: String::new(),
        },
    )]);
    let settings = PluginSettings {
        is_enabled: true,
        is_alerting: true,
        ..PluginSettings::default()
    };
    let restarted = NotchState {
        plugins: PluginRegistry {
            records,
            settings: BTreeMap::from([(named("focus"), settings)]),
            ..PluginRegistry::default()
        },
        ..NotchState::default()
    };
    let (found, nothing) = step(
        restarted,
        Event::PluginReported(PluginReport::Found(vec![named("focus")])),
    );
    assert_eq!(nothing, []);

    let (_, armed) = step(found, described("focus", true));
    assert_eq!(
        armed,
        [PluginTask::Arm {
            identifier: named("focus"),
            at: Some(NOW - 600),
        }]
    );
}

fn step(state: NotchState, event: Event) -> (NotchState, Vec<PluginTask>) {
    let previous = state.clone();
    let next = reduce(state, event.clone());
    let asked = tasks(&previous, &event, &next);
    (next, asked)
}

fn alarmed(state: NotchState, at: u64) -> (NotchState, Vec<PluginTask>) {
    let changes = Changes {
        alarm: Some(AlarmChange::Set(at)),
        kept: None,
    };
    let event = answered(&state, started(), Ok(Answer::Command(None)), changes);
    step(state, event)
}

fn woke(state: NotchState, title: Option<&str>) -> (NotchState, Vec<PluginTask>) {
    let alert = title.map(|title| Alert {
        title: title.to_owned(),
        detail: Some("Take 5 minutes.".to_owned()),
    });
    let event = answered(
        &state,
        Question::Wake,
        Ok(Answer::Wake(alert)),
        Changes::default(),
    );
    step(state, event)
}

fn with_focus() -> NotchState {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    [
        Event::AgentAnnounced(AgentIdentity {
            identifier: AgentIdentifier("agent".to_owned()),
            display_name: "Agent".to_owned(),
            appearance: AgentAppearance {
                background: color,
                foreground: color,
            },
            logo: None,
        }),
        Event::SessionStarted(Session {
            identifier: SessionIdentifier("session".to_owned()),
            agent_identifier: AgentIdentifier("agent".to_owned()),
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
        }),
        Event::PluginReported(PluginReport::Found(vec![named("focus"), named("quiet")])),
        described("focus", true),
        described("quiet", false),
        manage(PluginIntent::Enable(named("focus"))),
        manage(PluginIntent::Enable(named("quiet"))),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce)
}

fn alerting() -> NotchState {
    reduce(with_focus(), grant("focus"))
}

fn described(name: &str, asks_for_alerts: bool) -> Event {
    let display_name = if asks_for_alerts { "Focus" } else { "Quiet" };
    Event::PluginReported(PluginReport::Described {
        identifier: named(name),
        outcome: Ok(PluginDescription {
            contract_version: 2,
            asks_for_alerts,
            links: Default::default(),
            display_name: display_name.to_owned(),
            logo: None,
            digest: String::new(),
            contributions: Contributions {
                has_indicator: true,
                commands: vec![Command {
                    identifier: CommandIdentifier("start".to_owned()),
                    title: "Start".to_owned(),
                }],
                has_panel: false,
            },
            asks: Access::default(),
            folders: Vec::new(),
            settings: Vec::new(),
            credentials: Vec::new(),
        }),
    })
}

fn started() -> Question {
    Question::Command(CommandIdentifier("start".to_owned()))
}

fn disarmed() -> PluginTask {
    PluginTask::Arm {
        identifier: named("focus"),
        at: None,
    }
}

fn due(at: u64, moment: u64) -> Event {
    Event::PluginReported(PluginReport::Due {
        identifier: named("focus"),
        at,
        moment,
    })
}

fn answered(
    state: &NotchState,
    question: Question,
    outcome: Result<Answer, PluginFailure>,
    changes: Changes,
) -> Event {
    Event::PluginReported(PluginReport::Answered {
        identifier: named("focus"),
        generation: state.plugins.generation_of(&named("focus")),
        question,
        outcome,
        changes,
    })
}

fn ask(state: &NotchState, question: Question) -> PluginTask {
    PluginTask::Ask {
        identifier: named("focus"),
        generation: state.plugins.generation_of(&named("focus")),
        question,
        access: Access::default(),
        situation: state.plugins.situation(&named("focus")),
    }
}

fn grant(name: &str) -> Event {
    manage(PluginIntent::Grant {
        plugin: named(name),
        capability: Capability::Alerts,
    })
}

fn revoke(name: &str) -> Event {
    manage(PluginIntent::Revoke {
        plugin: named(name),
        capability: Capability::Alerts,
    })
}

fn manage(intent: PluginIntent) -> Event {
    Event::IntentReceived(Intent::ManagePlugin(intent))
}

fn named(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

fn request() -> Request {
    Request {
        identifier: RequestIdentifier("request".to_owned()),
        asked_at: EpochMilliseconds(0),
        session_identifier: SessionIdentifier("session".to_owned()),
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
