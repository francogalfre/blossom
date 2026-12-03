use std::fs;
use std::sync::Arc;
use std::time::Duration;

use blossom_application::plugin::{
    Access, AlarmChange, Alert, Answer, Block, Changes, CommandIdentifier, Indicator,
    PluginFailure, PluginKind, PluginReport, PluginTask, Question, Situation, TimedRow, Timer,
};
use blossom_application::ports::PluginHost;
use blossom_protocol::plugin::{Moment, Refusal};

use super::clock::Clock;
use super::fixture::{self, Reports, TemporaryFolder, listening, named};
use super::host::ExtismPluginHost;
use super::internet::Internet;
use super::memory::CredentialMemory;
use super::sandbox;

const NOW: u64 = 1_764_583_200;
const KEPT: &str = "kept by waking";

struct Fixed;

impl Clock for Fixed {
    fn now(&self) -> Result<Moment, Refusal> {
        Ok(Moment {
            seconds: NOW,
            offset_seconds: 0,
        })
    }
}

#[test]
fn a_plugin_of_the_second_version_is_described_with_the_alerts_it_asks_for() {
    let description = sandbox::describe(PluginKind::Module, fixture::waking()).unwrap();

    assert_eq!(description.contract_version, 2);
    assert!(description.asks_for_alerts);
}

#[test]
fn an_alarm_needs_the_alerts_and_falls_within_its_bounds() {
    let (host, reports, _folder) = hosting("waking-alarm");

    let (outcome, changes) = asked(&host, &reports, command("arm"), situation(false, ""));
    assert_eq!(said(outcome), "not granted");
    assert_eq!(changes.alarm, None);

    let (outcome, changes) = asked(&host, &reports, command("soon"), situation(true, ""));
    assert_eq!(said(outcome), "not allowed");
    assert_eq!(changes.alarm, None);

    let (outcome, changes) = asked(&host, &reports, command("arm"), situation(true, ""));
    assert_eq!(said(outcome), "done");
    assert_eq!(changes.alarm, Some(AlarmChange::Set(NOW + 60)));

    let (outcome, changes) = asked(&host, &reports, command("clear"), situation(true, ""));
    assert_eq!(said(outcome), "done");
    assert_eq!(changes.alarm, Some(AlarmChange::Cleared));
}

#[test]
fn a_plugin_keeps_a_small_text_that_the_next_call_reads_back() {
    let (host, reports, _folder) = hosting("waking-kept");

    let (outcome, changes) = asked(&host, &reports, command("keep"), situation(false, ""));
    assert_eq!(said(outcome), "done");
    assert_eq!(changes.kept.as_deref(), Some(KEPT));

    let (outcome, changes) = asked(&host, &reports, command("flood"), situation(false, ""));
    assert_eq!(said(outcome), "too large");
    assert_eq!(changes.kept, None);

    let (outcome, _) = asked(&host, &reports, Question::Indicator, situation(false, ""));
    assert_eq!(
        outcome,
        Ok(Answer::TimedIndicator {
            indicator: Indicator {
                label: "Kept".to_owned(),
                value: KEPT.to_owned(),
            },
            timer: Timer::Until(NOW + 600),
        })
    );
}

#[test]
fn a_plugin_of_the_first_version_keeps_nothing_and_sets_no_alarm() {
    let (host, reports, _folder) = hosting("waking-first");
    let first = Situation {
        contract_version: 1,
        is_alerting: true,
        kept: String::new(),
        links: Default::default(),
    };

    let (outcome, _) = asked(&host, &reports, command("keep"), first.clone());
    assert_eq!(said(outcome), "not granted");
    let (outcome, _) = asked(&host, &reports, command("arm"), first.clone());
    assert_eq!(said(outcome), "not granted");
    let (outcome, _) = asked(&host, &reports, Question::Indicator, first);
    assert_eq!(
        outcome,
        Ok(Answer::Indicator(Some(Indicator {
            label: "Kept".to_owned(),
            value: "not granted".to_owned(),
        })))
    );
}

#[test]
fn a_woken_plugin_alerts_and_its_panel_draws_a_timer() {
    let (host, reports, _folder) = hosting("waking-woken");

    let (outcome, _) = asked(&host, &reports, Question::Wake, situation(true, KEPT));
    assert_eq!(
        outcome,
        Ok(Answer::Wake(Some(Alert {
            title: "Woken".to_owned(),
            detail: Some(KEPT.to_owned()),
        })))
    );
    let (outcome, _) = asked(&host, &reports, Question::Panel, situation(true, ""));
    let Ok(Answer::Panel(panel)) = outcome else {
        panic!("the panel was not shown: {outcome:?}");
    };
    assert_eq!(
        panel.blocks,
        vec![Block::Timers(vec![TimedRow {
            title: "Since".to_owned(),
            subtitle: None,
            timer: Timer::Since(NOW),
        }])]
    );
}

#[test]
fn an_alarm_that_is_due_is_reported_once_and_one_taken_back_never() {
    let (host, reports, _folder) = hosting("waking-due");

    host.perform(PluginTask::Arm {
        identifier: named("later"),
        at: Some(NOW + 3_600),
    });
    host.perform(PluginTask::Arm {
        identifier: named("later"),
        at: None,
    });
    host.perform(PluginTask::Arm {
        identifier: named("waking"),
        at: Some(NOW - 10),
    });

    assert_eq!(
        reports.next(),
        PluginReport::Due {
            identifier: named("waking"),
            at: NOW - 10,
            moment: NOW,
        }
    );
    assert_eq!(reports.within(Duration::from_secs(1)), None);
}

fn hosting(name: &str) -> (ExtismPluginHost, Reports, TemporaryFolder) {
    let temporary = TemporaryFolder::new(name);
    fs::write(temporary.path().join("waking.wasm"), fixture::waking()).unwrap();
    let (sink, reports) = listening();
    let host = ExtismPluginHost::reaching(
        temporary.path().to_path_buf(),
        None,
        Arc::new(Internet),
        Arc::new(Fixed),
        Arc::new(CredentialMemory::default()),
    );
    host.start(sink);
    assert!(matches!(reports.next(), PluginReport::Found(_)));
    reports.described(1);
    (host, reports, temporary)
}

fn asked(
    host: &ExtismPluginHost,
    reports: &Reports,
    question: Question,
    situation: Situation,
) -> (Result<Answer, PluginFailure>, Changes) {
    host.perform(PluginTask::Ask {
        identifier: named("waking"),
        generation: 1,
        question,
        access: Access::default(),
        situation,
    });
    reports.changed()
}

fn situation(is_alerting: bool, kept: &str) -> Situation {
    Situation {
        contract_version: 2,
        is_alerting,
        kept: kept.to_owned(),
        links: Default::default(),
    }
}

fn command(identifier: &str) -> Question {
    Question::Command(CommandIdentifier(identifier.to_owned()))
}

fn said(outcome: Result<Answer, PluginFailure>) -> String {
    match outcome {
        Ok(Answer::Command(Some(panel))) => match panel.blocks.as_slice() {
            [Block::Rows(rows)] => rows[0].value.clone().unwrap_or_default(),
            blocks => panic!("the answer held {blocks:?}"),
        },
        other => panic!("the command answered {other:?}"),
    }
}
