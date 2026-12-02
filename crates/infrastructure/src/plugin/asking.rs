use std::fs;
use std::sync::Arc;
use std::time::Duration;

use blossom_application::catalog::CatalogEntry;
use blossom_application::plugin::{
    Access, Answer, Block, Button, CommandIdentifier, Contributions, Indicator, Panel,
    PluginFailure, PluginKind, PluginReport, PluginTask, Question, Rejection, Row, Situation,
};
use blossom_application::ports::PluginHost;

use super::fixture::{self, Export, Reports, TemporaryFolder, listening, named};
use super::sandbox::Sandbox;
use super::surroundings::Surroundings;
use super::{CredentialMemory, ExtismPluginHost};
use crate::catalog::digest;

const DESCRIBED: &str = r#"{"contractVersion":1,"displayName":"Fixture","contributions":{"indicator":true,"panel":true}}"#;
const SHORT_PANEL: &str = r#"{"title":"Fixture"}"#;
const AT_ONCE: Duration = Duration::from_millis(200);
const PAST_A_CUT_OFF: Duration = Duration::from_millis(2500);
const FIRST_GENERATION: u64 = 1;
const COUNTING: &str = "export function describe() { return JSON.stringify({ contractVersion: 1, displayName: \"Counter\", contributions: { indicator: true } }); }\nlet count = 0;\nexport function indicator() { count += 1; return JSON.stringify({ label: \"Count\", value: String(count) }); }\n";

#[test]
fn the_sample_plugin_answers_its_three_contributions_and_remembers_between_calls() {
    let (host, reports, _folder) = hosting("sample", &[("tally", fixture::tally())]);

    assert_eq!(
        asked(&host, &reports, "tally", Question::Indicator),
        Ok(Answer::Indicator(None))
    );
    for _ in 0..7 {
        assert_eq!(
            asked(&host, &reports, "tally", command("add")),
            Ok(Answer::Command(None))
        );
    }
    assert_eq!(
        asked(&host, &reports, "tally", Question::Indicator),
        Ok(Answer::Indicator(Some(Indicator {
            label: "Tally".to_owned(),
            value: "7".to_owned(),
        })))
    );
    assert_eq!(
        asked(&host, &reports, "tally", Question::Panel),
        Ok(Answer::Panel(tally_panel("7", "||||| ||")))
    );
    assert_eq!(
        asked(&host, &reports, "tally", command("reset")),
        Ok(Answer::Command(Some(tally_panel(
            "0",
            "nothing counted yet"
        ))))
    );
    assert_eq!(
        asked(&host, &reports, "tally", Question::Indicator),
        Ok(Answer::Indicator(None))
    );
}

#[test]
fn a_plugin_that_is_unloaded_starts_again_from_nothing() {
    let (host, reports, _folder) = hosting("unload", &[("tally", fixture::tally())]);
    asked(&host, &reports, "tally", command("add")).unwrap();
    assert!(matches!(
        asked(&host, &reports, "tally", Question::Indicator),
        Ok(Answer::Indicator(Some(_)))
    ));

    unload(&host, "tally");

    assert_eq!(
        asked(&host, &reports, "tally", Question::Indicator),
        Ok(Answer::Indicator(None))
    );
}

#[test]
fn a_plugin_that_never_answers_is_cut_off_and_holds_nobody_back() {
    let hanging = fixture::exporting(&[
        ("describe", Export::Answering(DESCRIBED)),
        ("indicator", Export::Forever),
        ("panel", Export::Answering(SHORT_PANEL)),
    ]);
    let (host, reports, _folder) = hosting(
        "hanging",
        &[("hanging", hanging), ("tally", fixture::tally())],
    );
    asked(&host, &reports, "tally", Question::Indicator).unwrap();

    ask(&host, "hanging", Question::Indicator);
    ask(&host, "tally", Question::Indicator);

    let (first, _, outcome) = reports.answer();
    assert_eq!(first, named("tally"));
    assert_eq!(outcome, Ok(Answer::Indicator(None)));
    let (second, question, outcome) = reports.answer();
    assert_eq!(second, named("hanging"));
    assert_eq!(question, Question::Indicator);
    assert_eq!(outcome, Err(PluginFailure::Exhausted));
    assert!(matches!(
        asked(&host, &reports, "hanging", Question::Panel),
        Ok(Answer::Panel(_))
    ));
}

#[test]
fn a_script_added_from_a_file_takes_the_place_of_a_module_and_answers_like_one() {
    let (host, reports, folder) = hosting("script", &[("counter", fixture::tally())]);
    let picked = TemporaryFolder::new("script-picked");
    let source = picked.path().join("Counter.js");
    fs::write(&source, COUNTING).unwrap();

    host.perform(PluginTask::Install(source));

    let PluginReport::Installed {
        identifier,
        description,
    } = reports.next()
    else {
        panic!("the script was not added");
    };
    assert_eq!(identifier, named("counter"));
    assert_eq!(description.display_name, "Counter");
    assert_eq!(
        fs::read_to_string(folder.path().join("counter.js")).unwrap(),
        COUNTING
    );
    assert!(!folder.path().join("counter.wasm").exists());
    for count in ["1", "2"] {
        assert_eq!(
            asked(&host, &reports, "counter", Question::Indicator),
            Ok(Answer::Indicator(Some(Indicator {
                label: "Count".to_owned(),
                value: count.to_owned(),
            })))
        );
    }
}

#[test]
fn a_script_that_never_answers_is_cut_off_and_holds_nobody_back() {
    let (host, reports, folder) = hosting("script-hanging", &[("tally", fixture::tally())]);
    let endless = COUNTING.replace("count += 1;", "for (;;) {}");
    fs::write(folder.path().join("endless.js"), &endless).unwrap();
    asked(&host, &reports, "tally", Question::Indicator).unwrap();

    ask(&host, "endless", Question::Indicator);
    ask(&host, "tally", Question::Indicator);

    let (first, _, outcome) = reports.answer();
    assert_eq!(first, named("tally"));
    assert_eq!(outcome, Ok(Answer::Indicator(None)));
    let (second, _, outcome) = reports.answer();
    assert_eq!(second, named("endless"));
    assert_eq!(outcome, Err(PluginFailure::Exhausted));
}

#[test]
fn a_script_from_the_catalog_is_stored_as_a_script_once_it_is_what_its_entry_says() {
    let (host, reports, folder) = hosting("script-catalog", &[("counter", fixture::tally())]);
    let entry = CatalogEntry {
        identifier: named("counter"),
        version: "0.1.0".to_owned(),
        kind: PluginKind::Script,
        display_name: "Counter".to_owned(),
        description: "Blossom plugin: a count.".to_owned(),
        logo: None,
        size: COUNTING.len() as u64,
        digest: digest(COUNTING.as_bytes()),
        asks: Access::default(),
        credentials: Vec::new(),
        folders: Vec::new(),
        settings: Vec::new(),
        hidden: Vec::new(),
        contributions: Contributions {
            has_indicator: true,
            commands: Vec::new(),
            has_panel: false,
        },
        has_passed: true,
        asks_for_alerts: false,
    };

    host.perform(PluginTask::Admit {
        entry: Box::new(CatalogEntry {
            kind: PluginKind::Module,
            ..entry.clone()
        }),
        module: Arc::from(COUNTING.as_bytes()),
    });
    assert!(matches!(
        reports.next(),
        PluginReport::Unadmitted(Rejection {
            failure: PluginFailure::Unreadable(_),
            ..
        })
    ));
    host.perform(PluginTask::Admit {
        entry: Box::new(entry),
        module: Arc::from(COUNTING.as_bytes()),
    });

    assert!(matches!(reports.next(), PluginReport::Admitted { .. }));
    assert_eq!(
        fs::read_to_string(folder.path().join("counter.js")).unwrap(),
        COUNTING
    );
    assert!(!folder.path().join("counter.wasm").exists());
}

#[test]
fn a_call_that_failed_leaves_nothing_of_what_the_plugin_remembered() {
    let remembering = fixture::exporting(&[
        ("describe", Export::Answering(DESCRIBED)),
        ("indicator", Export::Marking("null")),
        ("panel", Export::TrappingOnceMarked(SHORT_PANEL)),
    ]);
    let (host, reports, _folder) = hosting("remembering", &[("remembering", remembering)]);

    assert!(asked(&host, &reports, "remembering", Question::Panel).is_ok());
    assert_eq!(
        asked(&host, &reports, "remembering", Question::Indicator),
        Ok(Answer::Indicator(None))
    );
    assert!(matches!(
        asked(&host, &reports, "remembering", Question::Panel),
        Err(PluginFailure::Unreadable(_))
    ));
    assert!(asked(&host, &reports, "remembering", Question::Panel).is_ok());
}

#[test]
fn a_plugin_thrown_away_answers_none_of_the_questions_it_had_waiting() {
    let stalling = fixture::exporting(&[
        ("describe", Export::Answering(DESCRIBED)),
        ("indicator", Export::Forever),
    ]);
    let (host, reports, _folder) = hosting("thrown", &[("stalling", stalling)]);
    for _ in 0..4 {
        ask(&host, "stalling", Question::Indicator);
    }

    unload(&host, "stalling");

    let mut answered = 0;
    while reports.within(PAST_A_CUT_OFF * 2).is_some() {
        answered += 1;
    }
    assert!(answered <= 1, "{answered} questions were answered");
}

#[test]
fn a_question_of_an_older_generation_is_not_asked_and_a_newer_one_starts_afresh() {
    let (host, reports, _folder) = hosting("generations", &[("tally", fixture::tally())]);
    ask_in(&host, 2, "tally", command("add"));
    let PluginReport::Answered { generation, .. } = reports.next() else {
        panic!("the host did not answer");
    };
    assert_eq!(generation, 2);

    ask_in(&host, 1, "tally", Question::Indicator);
    assert_eq!(reports.within(PAST_A_CUT_OFF), None);

    ask_in(&host, 3, "tally", Question::Indicator);
    assert_eq!(reports.answer().2, Ok(Answer::Indicator(None)));

    ask_in(&host, 3, "tally", command("add"));
    assert_eq!(reports.answer().2, Ok(Answer::Command(None)));
    host.perform(PluginTask::Unload {
        identifier: named("tally"),
        generation: 3,
    });
    ask_in(&host, 3, "tally", Question::Indicator);
    assert!(matches!(reports.answer().2, Ok(Answer::Indicator(Some(_)))));
}

#[test]
fn questions_past_what_a_plugin_may_have_waiting_fail_at_once() {
    let hanging = fixture::exporting(&[
        ("describe", Export::Answering(DESCRIBED)),
        ("indicator", Export::Forever),
    ]);
    let (host, reports, _folder) = hosting("waiting", &[("hanging", hanging)]);

    for _ in 0..12 {
        ask(&host, "hanging", Question::Indicator);
    }

    for _ in 0..3 {
        let Some(PluginReport::Answered { outcome, .. }) = reports.within(AT_ONCE) else {
            panic!("a question that could not wait was not refused at once");
        };
        assert_eq!(outcome, Err(PluginFailure::Exhausted));
    }
    unload(&host, "hanging");
}

#[test]
fn an_indicator_that_breaks_the_contract_is_not_kept() {
    for indicator in [
        "not an indicator",
        r#"{"label":"Tally"}"#,
        r#"{"label":"","value":"3"}"#,
        r#"{"label":"two\nlines","value":"3"}"#,
        r#"{"label":"Tally","value":"3\u202e"}"#,
        r#"{"label":"Tally\u200b","value":"3"}"#,
        r#"{"label":"Tally","value":"123456789012345678901234567890123"}"#,
    ] {
        assert!(
            matches!(
                answer("indicator", indicator, &Question::Indicator),
                Err(PluginFailure::Invalid(_))
            ),
            "{indicator}"
        );
    }
    assert_eq!(
        answer("indicator", "null", &Question::Indicator),
        Ok(Answer::Indicator(None))
    );
}

#[test]
fn a_panel_that_breaks_the_contract_is_not_kept() {
    let rows = |count: usize| {
        let rows = vec![r#"{"title":"Row"}"#; count].join(",");
        format!(r#"{{"title":"Fixture","blocks":[{{"block":"rows","rows":[{rows}]}}]}}"#)
    };
    for panel in [
        r#"{"subtitle":"No title"}"#.to_owned(),
        r#"{"title":"Fixture","blocks":[{"block":"image","url":"https://example.com/a.png"}]}"#
            .to_owned(),
        r#"{"title":"Fixture","blocks":[{"block":"markup","html":"<b>3</b>"}]}"#.to_owned(),
        r#"{"title":"Fixture","blocks":[{"block":"code","text":"a\u200bb"}]}"#.to_owned(),
        r#"{"title":"Fixture","blocks":[{"block":"code","text":"\u001b[31mred"}]}"#.to_owned(),
        r#"{"title":"Fixture","blocks":[{"block":"chips","chips":[]}]}"#.to_owned(),
        r#"{"title":"Fixture","blocks":[{"block":"buttons","buttons":[{"label":"Go","commandId":"Not An Identifier"}]}]}"#
            .to_owned(),
        rows(33),
    ] {
        assert!(
            matches!(
                answer("panel", &panel, &Question::Panel),
                Err(PluginFailure::Invalid(_))
            ),
            "{panel}"
        );
    }
    assert!(answer("panel", &rows(32), &Question::Panel).is_ok());
    assert_eq!(
        answer(
            "panel",
            r#"{"title":"Fixture","blocks":[{"block":"code","text":"first\n\tsecond"}]}"#,
            &Question::Panel
        ),
        Ok(Answer::Panel(Panel {
            title: "Fixture".to_owned(),
            subtitle: None,
            blocks: vec![Block::Code("first\n\tsecond".to_owned())],
        }))
    );
}

#[test]
fn a_command_gets_its_identifier_and_may_answer_with_nothing_or_a_panel() {
    let add = Question::Command(CommandIdentifier("add".to_owned()));

    assert_eq!(answer("command", "{}", &add), Ok(Answer::Command(None)));
    assert!(matches!(
        answer("command", r#"{"panel":{"title":"Fixture"}}"#, &add),
        Ok(Answer::Command(Some(_)))
    ));
    assert!(matches!(
        answer("command", r#"{"panel":{"title":""}}"#, &add),
        Err(PluginFailure::Invalid(_))
    ));
}

#[test]
fn a_call_that_traps_or_is_not_exported_fails_with_a_plain_reason() {
    let trapping = fixture::exporting(&[("indicator", Export::Trapping)]);
    let mut sandbox = Sandbox::open(
        PluginKind::Module,
        trapping,
        &Access::default(),
        &Surroundings::default(),
    )
    .unwrap();

    for question in [Question::Indicator, Question::Panel] {
        let Err(PluginFailure::Unreadable(detail)) = sandbox.asked(&question) else {
            panic!("the call did not fail as unreadable");
        };
        assert!(!detail.is_empty());
        assert!(!detail.contains('\n'), "{detail:?}");
    }
}

fn hosting(
    name: &str,
    modules: &[(&str, Vec<u8>)],
) -> (ExtismPluginHost, Reports, TemporaryFolder) {
    let temporary = TemporaryFolder::new(name);
    for (identifier, module) in modules {
        let file = temporary.path().join(identifier).with_extension("wasm");
        fs::write(file, module).unwrap();
    }
    let (sink, reports) = listening();
    let host = ExtismPluginHost::new(
        temporary.path().to_path_buf(),
        None,
        Arc::new(CredentialMemory::default()),
    );
    host.start(sink);
    assert!(matches!(reports.next(), PluginReport::Found(_)));
    reports.described(modules.len());
    (host, reports, temporary)
}

fn unload(host: &ExtismPluginHost, name: &str) {
    host.perform(PluginTask::Unload {
        identifier: named(name),
        generation: FIRST_GENERATION + 1,
    });
}

fn ask(host: &ExtismPluginHost, name: &str, question: Question) {
    ask_in(host, FIRST_GENERATION, name, question);
}

fn ask_in(host: &ExtismPluginHost, generation: u64, name: &str, question: Question) {
    host.perform(PluginTask::Ask {
        identifier: named(name),
        generation,
        question,
        access: Access::default(),
        situation: Situation::default(),
    });
}

fn asked(
    host: &ExtismPluginHost,
    reports: &Reports,
    name: &str,
    question: Question,
) -> Result<Answer, PluginFailure> {
    ask(host, name, question.clone());
    let (identifier, answered, outcome) = reports.answer();
    assert_eq!(identifier, named(name));
    assert_eq!(answered, question);
    outcome
}

fn answer(export: &str, answer: &str, question: &Question) -> Result<Answer, PluginFailure> {
    let module = fixture::exporting(&[(export, Export::Answering(answer))]);
    Sandbox::open(
        PluginKind::Module,
        module,
        &Access::default(),
        &Surroundings::default(),
    )?
    .asked(question)
}

fn command(identifier: &str) -> Question {
    Question::Command(CommandIdentifier(identifier.to_owned()))
}

fn tally_panel(count: &str, marks: &str) -> Panel {
    Panel {
        title: "Tally".to_owned(),
        subtitle: Some("Counted since Blossom started".to_owned()),
        blocks: vec![
            Block::Rows(vec![Row {
                title: "Count".to_owned(),
                subtitle: None,
                value: Some(count.to_owned()),
                status: None,
            }]),
            Block::Chips(vec!["Kept in memory".to_owned()]),
            Block::Code(marks.to_owned()),
            Block::Buttons(vec![
                Button {
                    label: "Add one".to_owned(),
                    command: CommandIdentifier("add".to_owned()),
                },
                Button {
                    label: "Start again".to_owned(),
                    command: CommandIdentifier("reset".to_owned()),
                },
            ]),
        ],
    }
}
