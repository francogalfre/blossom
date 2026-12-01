use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Command, CommandIdentifier, Contributions, PluginDescription, PluginFailure, PluginIdentifier,
    PluginReport, PluginTask, Rejection,
};
use blossom_application::ports::{EventSink, PluginHost};
use blossom_domain::logo::Logo;

use super::fixture::{self, TemporaryFolder};
use super::text::is_plain_line;
use super::{ExtismPluginHost, sandbox};

const PATIENCE: Duration = Duration::from_secs(60);

type Outcome = Result<PluginDescription, PluginFailure>;

#[test]
fn the_sample_plugin_is_described_with_its_three_contributions() {
    let description = sandbox::describe(fixture::tally()).unwrap();

    assert_eq!(description.display_name, "Tally");
    assert!(matches!(description.logo, Some(Logo::Path(_))));
    assert_eq!(
        description.contributions,
        Contributions {
            has_indicator: true,
            commands: vec![command("add", "Add one"), command("reset", "Start again")],
            has_panel: true,
        }
    );
}

#[test]
fn a_module_that_cannot_be_described_says_why() {
    let later = r#"{\"contractVersion\":2,\"displayName\":\"Later\"}"#;
    let nameless = r#"{\"contractVersion\":1,\"displayName\":\"\"}"#;

    assert_eq!(
        describe(&fixture::describing(later)),
        Err(PluginFailure::Incompatible(2))
    );
    for module in [
        fixture::describing("not a manifest"),
        fixture::describing(nameless),
        fixture::answering_with(64 * 1024 + 1),
    ] {
        assert!(matches!(describe(&module), Err(PluginFailure::Invalid(_))));
    }
    for module in ["this is not web assembly", "(module)", ""] {
        let Err(PluginFailure::Unreadable(detail)) = describe(module.as_bytes()) else {
            panic!("{module:?} was not unreadable");
        };
        assert!(
            is_plain_line(&detail, sandbox::MAXIMUM_DETAIL_LENGTH),
            "{detail:?}"
        );
    }
}

#[test]
fn a_module_that_never_answers_is_cut_off() {
    assert_eq!(
        describe(&fixture::describing_forever()),
        Err(PluginFailure::Exhausted)
    );
}

#[test]
fn a_module_gets_no_more_memory_than_a_plugin_may_have() {
    assert!(matches!(
        describe(&fixture::growing_past_the_memory(16)),
        Err(PluginFailure::Invalid(_))
    ));
    assert_eq!(
        describe(&fixture::growing_past_the_memory(1024)),
        Err(PluginFailure::Exhausted)
    );
    assert_eq!(
        describe(&fixture::answering_with(32 * 1024 * 1024)),
        Err(PluginFailure::Exhausted)
    );
}

#[test]
fn the_host_finds_the_modules_of_its_folder_and_describes_each() {
    let temporary = TemporaryFolder::new("discover");
    let later = r#"{\"contractVersion\":2,\"displayName\":\"Later\"}"#;
    fs::write(temporary.path().join("tally.wasm"), fixture::tally()).unwrap();
    fs::write(
        temporary.path().join("hanging.wasm"),
        fixture::describing_forever(),
    )
    .unwrap();
    fs::write(
        temporary.path().join("later.wasm"),
        fixture::describing(later),
    )
    .unwrap();
    fs::write(temporary.path().join("notes.txt"), "not a plugin").unwrap();
    let (sink, reports) = listening();

    ExtismPluginHost::new(temporary.path().to_path_buf()).start(sink);

    assert_eq!(
        reports.next(),
        PluginReport::Found(vec![named("hanging"), named("later"), named("tally")])
    );
    let described = reports.described(3);
    assert_eq!(described[&named("hanging")], Err(PluginFailure::Exhausted));
    assert_eq!(
        described[&named("later")],
        Err(PluginFailure::Incompatible(2))
    );
    assert_eq!(
        described[&named("tally")]
            .as_ref()
            .map(|description| description.display_name.as_str()),
        Ok("Tally")
    );
}

#[test]
fn a_host_without_a_folder_finds_nothing() {
    let temporary = TemporaryFolder::new("absent");
    let (sink, reports) = listening();

    ExtismPluginHost::new(temporary.path().join("plugins")).start(sink);

    assert_eq!(reports.next(), PluginReport::Found(Vec::new()));
    assert!(!temporary.path().join("plugins").exists());
}

#[test]
fn a_module_the_user_adds_is_copied_into_the_folder_under_a_usable_name() {
    let temporary = TemporaryFolder::new("install");
    let source = temporary.path().join("Blossom Tally.wasm");
    fs::write(&source, fixture::tally()).unwrap();
    let (host, reports) = started(temporary.path().join("plugins"));

    host.perform(PluginTask::Install(source.clone()));

    let PluginReport::Installed {
        identifier,
        description,
    } = reports.next()
    else {
        panic!("the module was not installed");
    };
    assert_eq!(identifier, named("blossom-tally"));
    assert_eq!(description.display_name, "Tally");
    assert_eq!(
        fs::read(temporary.path().join("plugins/blossom-tally.wasm")).unwrap(),
        fixture::tally()
    );
    assert!(source.exists());
}

#[test]
fn a_file_that_is_not_a_plugin_is_rejected_and_never_reaches_the_folder() {
    let temporary = TemporaryFolder::new("reject");
    let (host, reports) = started(temporary.path().join("plugins"));
    let later = r#"{\"contractVersion\":2,\"displayName\":\"Later\"}"#;
    let files = [
        ("notes.txt", b"not web assembly".to_vec()),
        ("later.wasm", fixture::describing(later)),
        ("hanging.wasm", fixture::describing_forever()),
    ];

    for (file_name, content) in &files {
        fs::write(temporary.path().join(file_name), content).unwrap();
        host.perform(PluginTask::Install(temporary.path().join(file_name)));
    }
    host.perform(PluginTask::Install(temporary.path().join("missing.wasm")));

    let mut rejected: Vec<Rejection> = (0..4)
        .map(|_| match reports.next() {
            PluginReport::Rejected(rejection) => rejection,
            other => panic!("the host reported {other:?}"),
        })
        .collect();
    rejected.sort_by(|one, other| one.file_name.cmp(&other.file_name));
    assert_eq!(rejected[0].file_name, "hanging.wasm");
    assert_eq!(rejected[0].failure, PluginFailure::Exhausted);
    assert_eq!(rejected[1].file_name, "later.wasm");
    assert_eq!(rejected[1].failure, PluginFailure::Incompatible(2));
    assert_eq!(rejected[2].file_name, "missing.wasm");
    assert!(matches!(rejected[2].failure, PluginFailure::Unreadable(_)));
    assert_eq!(rejected[3].file_name, "notes.txt");
    assert!(matches!(rejected[3].failure, PluginFailure::Unreadable(_)));
    assert!(!temporary.path().join("plugins").exists());
}

#[test]
fn removing_a_plugin_deletes_its_module_and_nothing_else() {
    let temporary = TemporaryFolder::new("remove");
    let plugins = temporary.path().join("plugins");
    fs::create_dir(&plugins).unwrap();
    fs::write(plugins.join("tally.wasm"), "module").unwrap();
    fs::write(plugins.join("weather.wasm"), "module").unwrap();
    fs::write(temporary.path().join("configuration.wasm"), "kept").unwrap();
    let host = ExtismPluginHost::new(plugins.clone());

    host.perform(PluginTask::Remove(named("tally")));
    host.perform(PluginTask::Remove(named("../configuration")));
    host.perform(PluginTask::Remove(named("missing")));

    assert!(!plugins.join("tally.wasm").exists());
    assert!(plugins.join("weather.wasm").exists());
    assert!(temporary.path().join("configuration.wasm").exists());
}

struct Reports(Receiver<PluginReport>);

impl Reports {
    fn next(&self) -> PluginReport {
        self.0
            .recv_timeout(PATIENCE)
            .expect("the host reported nothing")
    }

    fn described(&self, count: usize) -> BTreeMap<PluginIdentifier, Outcome> {
        (0..count)
            .map(|_| match self.next() {
                PluginReport::Described {
                    identifier,
                    outcome,
                } => (identifier, outcome),
                other => panic!("the host reported {other:?}"),
            })
            .collect()
    }
}

fn listening() -> (EventSink, Reports) {
    let (sender, receiver) = mpsc::channel();
    let sink: EventSink = Arc::new(move |events| {
        for event in events {
            if let Event::PluginReported(report) = event {
                let _ = sender.send(report);
            }
        }
    });
    (sink, Reports(receiver))
}

fn started(folder: PathBuf) -> (ExtismPluginHost, Reports) {
    let (sink, reports) = listening();
    let host = ExtismPluginHost::new(folder);
    host.start(sink);
    assert_eq!(reports.next(), PluginReport::Found(Vec::new()));
    (host, reports)
}

fn describe(module: &[u8]) -> Outcome {
    sandbox::describe(module.to_vec())
}

fn named(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

fn command(identifier: &str, title: &str) -> Command {
    Command {
        identifier: CommandIdentifier(identifier.to_owned()),
        title: title.to_owned(),
    }
}
