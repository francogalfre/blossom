use std::fs;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use blossom_application::adapter::{AdapterIdentifier, LaunchNumber, StopReason};
use blossom_application::configuration::AdapterCommand;
use blossom_application::event::Event;
use blossom_application::intent::Intent;
use blossom_application::notch::Notch;
use blossom_application::outcome::Outcome;
use blossom_application::plugin::{
    Block, Capability, CommandIdentifier, FolderName, FolderRefusal, Indicator, InstalledPlugin,
    PanelContent, PluginIntent, PluginStatus,
};
use blossom_application::ports::{AdapterHost, EventSink};
use blossom_application::signal::Signal;
use blossom_application::state::{NotchState, PanelForm};
use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::fixture::{self, TemporaryFolder, named};
use super::server::Server;
use super::{CredentialMemory, ExtismPluginHost};
use crate::storage::FileConfigurationStore;

const PATIENCE: Duration = Duration::from_secs(60);
const NOT_GRANTED: &str = "refused: NotGranted";

#[test]
fn the_sample_plugin_goes_from_a_file_to_its_three_contributions_through_the_core() {
    let temporary = TemporaryFolder::new("journey");
    let configuration = temporary.path().join("configuration.json");
    let plugins = temporary.path().join("plugins");
    let picked = temporary.path().join("Tally.wasm");
    fs::write(&picked, fixture::tally()).unwrap();
    fs::write(
        &configuration,
        r#"{ "adapters": [{ "command": "agent" }] }"#,
    )
    .unwrap();
    let adapters = Arc::new(Adapters::default());
    let notch = Notch::start(
        Arc::new(FileConfigurationStore::new(configuration.clone())),
        adapters.clone(),
        Arc::new(ExtismPluginHost::new(
            plugins.clone(),
            None,
            Arc::new(CredentialMemory::default()),
        )),
    )
    .unwrap();
    let states = States::of(&notch);
    adapters.report(Event::AgentAnnounced(agent()));
    adapters.report(Event::SessionStarted(session()));

    notch.send(manage(PluginIntent::Install(picked)));
    let added = states.until(|state| state.plugins.is_enabled(&named("tally")));
    assert!(matches!(tally(&added).status, PluginStatus::Loaded(_)));
    assert!(plugins.join("tally.wasm").exists());
    assert_eq!(tally(&added).indicator, None);
    assert_eq!(added.plugins.indicator_round, 0);

    for _ in 0..3 {
        notch.send(run("add"));
    }
    notch.send(Intent::RestPointer);
    let peeking = states.until(|state| tally(state).indicator.is_some());
    assert_eq!(peeking.panel, Some(PanelForm::Peek));
    assert_eq!(tally(&peeking).indicator, Some(counted("3")));
    assert_eq!(peeking.plugins.indicator_round, 1);

    notch.send(Intent::MovePointerAway);
    notch.send(Intent::RestPointer);
    let peeking_again = states.until(|state| state.panel == Some(PanelForm::Peek));
    assert_eq!(peeking_again.plugins.indicator_round, 1);

    notch.report(Signal::IndicatorsAged { round: 1 });
    notch.send(Intent::MovePointerAway);
    notch.send(Intent::RestPointer);
    let aged = states.until(|state| state.plugins.indicator_round == 2);
    assert_eq!(aged.panel, Some(PanelForm::Peek));

    notch.send(Intent::MovePointerAway);
    notch.send(run("add"));
    notch.send(Intent::RestPointer);
    let refreshed = states.until(|state| tally(state).indicator == Some(counted("4")));
    assert_eq!(refreshed.plugins.indicator_round, 3);

    notch.send(manage(PluginIntent::OpenPanel(named("tally"))));
    let shown = states.until(|state| count_in_the_panel(state).is_some());
    assert_eq!(count_in_the_panel(&shown).as_deref(), Some("4"));

    notch.send(run("reset"));
    states.until(|state| count_in_the_panel(state).as_deref() == Some("0"));
    notch.send(run("add"));
    states.until(|state| count_in_the_panel(state).as_deref() == Some("1"));

    notch.send(manage(PluginIntent::Disable(named("tally"))));
    let off = states.until(|state| !state.plugins.is_enabled(&named("tally")));
    assert_eq!(off.plugins.panel, None);
    assert_eq!(tally(&off).indicator, None);
    assert!(
        fs::read_to_string(&configuration)
            .unwrap()
            .contains(r#""enabled": false"#)
    );

    notch.send(manage(PluginIntent::Remove(named("tally"))));
    let removed = states.until(|state| state.plugins.installed.is_empty());
    assert!(removed.plugins.settings.is_empty());
    let asked = Instant::now();
    while plugins.join("tally.wasm").exists() {
        assert!(asked.elapsed() < PATIENCE, "the module was not deleted");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_plugin_reaches_the_network_only_while_the_user_grants_it_through_the_core() {
    let server = Server::start();
    let temporary = TemporaryFolder::new("journey-grant");
    let configuration = temporary.path().join("configuration.json");
    let plugins = temporary.path().join("plugins");
    let home = temporary.path().join("home");
    fs::create_dir(&plugins).unwrap();
    fs::create_dir_all(home.join("granted")).unwrap();
    fs::write(home.join("granted/endpoint.txt"), server.url("/")).unwrap();
    fs::write(plugins.join("probe.wasm"), fixture::probe()).unwrap();
    fs::write(
        &configuration,
        r#"{ "plugins": { "probe": { "enabled": true } } }"#,
    )
    .unwrap();
    let notch = Notch::start(
        Arc::new(FileConfigurationStore::new(configuration.clone())),
        Arc::new(Adapters::default()),
        Arc::new(ExtismPluginHost::new(
            plugins,
            Some(home),
            Arc::new(CredentialMemory::default()),
        )),
    )
    .unwrap();
    let states = States::of(&notch);
    states.until(|state| {
        state.plugins.is_enabled(&named("probe"))
            && state
                .plugins
                .installed
                .iter()
                .any(|plugin| matches!(plugin.status, PluginStatus::Loaded(_)))
    });

    notch.send(manage(PluginIntent::Grant {
        plugin: named("probe"),
        capability: Capability::Files,
    }));
    notch.send(fetch());
    let refused = states.until(|state| fetched(state).is_some());
    assert_eq!(fetched(&refused).as_deref(), Some(NOT_GRANTED));
    assert_eq!(server.requests(), Vec::<String>::new());

    notch.send(manage(PluginIntent::Grant {
        plugin: named("probe"),
        capability: Capability::Network,
    }));
    notch.send(fetch());
    let reached = states.until(|state| fetched(state).is_some_and(|value| value != NOT_GRANTED));
    assert_eq!(fetched(&reached).as_deref(), Some("ok: 200 sunny"));
    assert_eq!(server.requests().len(), 1);
    assert!(
        fs::read_to_string(&configuration)
            .unwrap()
            .contains("127.0.0.1")
    );

    notch.send(manage(PluginIntent::Revoke {
        plugin: named("probe"),
        capability: Capability::Network,
    }));
    notch.send(fetch());
    states.until(|state| fetched(state).as_deref() == Some(NOT_GRANTED));
    assert_eq!(server.requests().len(), 1);
    assert!(
        !fs::read_to_string(&configuration)
            .unwrap()
            .contains("127.0.0.1")
    );
}

#[test]
fn a_folder_the_user_chooses_is_read_by_its_name_until_it_is_forgotten() {
    let temporary = TemporaryFolder::new("journey-folder");
    let configuration = temporary.path().join("configuration.json");
    let plugins = temporary.path().join("plugins");
    let home = temporary.path().join("home");
    fs::create_dir(&plugins).unwrap();
    fs::create_dir_all(home.join("work")).unwrap();
    fs::create_dir_all(temporary.path().join("elsewhere")).unwrap();
    fs::write(home.join("work/notes.txt"), "notes").unwrap();
    fs::write(plugins.join("probe.wasm"), fixture::probe()).unwrap();
    fs::write(
        &configuration,
        r#"{ "plugins": { "probe": { "enabled": true } } }"#,
    )
    .unwrap();
    let notch = Notch::start(
        Arc::new(FileConfigurationStore::new(configuration.clone())),
        Arc::new(Adapters::default()),
        Arc::new(ExtismPluginHost::new(
            plugins,
            Some(home.clone()),
            Arc::new(CredentialMemory::default()),
        )),
    )
    .unwrap();
    let states = States::of(&notch);
    states.until(|state| {
        state
            .plugins
            .installed
            .iter()
            .any(|plugin| matches!(plugin.status, PluginStatus::Loaded(_)))
    });
    let work = FolderName("work".to_owned());
    let choose = |path: std::path::PathBuf| {
        manage(PluginIntent::ChooseFolder {
            plugin: named("probe"),
            folder: work.clone(),
            path,
        })
    };

    notch.send(read_chosen());
    let refused = states.until(|state| row(state, "folder").is_some());
    assert_eq!(row(&refused, "folder").as_deref(), Some(NOT_GRANTED));
    notch.send(manage(PluginIntent::ClosePanel));

    notch.send(choose(home.join("work")));
    states.until(|state| !state.plugins.access(&named("probe")).folders.is_empty());
    assert!(
        fs::read_to_string(&configuration)
            .unwrap()
            .contains("~/work")
    );
    notch.send(read_chosen());
    states.until(|state| row(state, "folder").as_deref() == Some("ok: notes"));
    notch.send(manage(PluginIntent::ClosePanel));

    notch.send(choose(temporary.path().join("elsewhere")));
    let outside = states.until(|state| state.plugins.refused_folder.is_some());
    assert_eq!(
        outside
            .plugins
            .refused_folder
            .as_ref()
            .map(|refused| refused.refusal),
        Some(FolderRefusal::OutsideHome)
    );
    assert_eq!(
        outside.plugins.access(&named("probe")).folders[&work],
        "~/work"
    );
    notch.send(choose(home.clone()));
    let whole = states.until(|state| {
        state
            .plugins
            .refused_folder
            .as_ref()
            .is_some_and(|refused| refused.refusal == FolderRefusal::WholeHome)
    });
    assert_eq!(
        whole.plugins.access(&named("probe")).folders[&work],
        "~/work"
    );

    notch.send(manage(PluginIntent::ForgetFolder {
        plugin: named("probe"),
        folder: work.clone(),
    }));
    states.until(|state| state.plugins.access(&named("probe")).folders.is_empty());
    notch.send(read_chosen());
    states.until(|state| row(state, "folder").as_deref() == Some(NOT_GRANTED));
    assert!(
        !fs::read_to_string(&configuration)
            .unwrap()
            .contains("~/work")
    );
}

#[derive(Default)]
struct Adapters {
    sink: Mutex<Option<EventSink>>,
}

impl Adapters {
    fn report(&self, event: Event) {
        let sink = self.sink.lock().unwrap().clone().unwrap();
        sink(vec![event]);
    }
}

impl AdapterHost for Adapters {
    fn launch(
        &self,
        _launch_number: LaunchNumber,
        _adapter_identifier: &AdapterIdentifier,
        _command: &AdapterCommand,
        sink: EventSink,
    ) -> Result<(), StopReason> {
        *self.sink.lock().unwrap() = Some(sink);
        Ok(())
    }

    fn end(&self, _launch_number: LaunchNumber) {}

    fn shut_down(&self) {}

    fn answer(&self, _request_identifier: &RequestIdentifier, _outcome: &Outcome) {}
}

struct States(Receiver<NotchState>);

impl States {
    fn of(notch: &Notch) -> Self {
        let (sender, receiver) = mpsc::channel();
        notch.subscribe(Box::new(move |state| {
            let _ = sender.send(state.clone());
        }));
        Self(receiver)
    }

    fn until(&self, is_expected: impl Fn(&NotchState) -> bool) -> NotchState {
        loop {
            let state = self
                .0
                .recv_timeout(PATIENCE)
                .expect("the notch never reached the expected state");
            if is_expected(&state) {
                return state;
            }
        }
    }
}

fn tally(state: &NotchState) -> &InstalledPlugin {
    state
        .plugins
        .installed
        .iter()
        .find(|plugin| plugin.identifier == named("tally"))
        .expect("the sample plugin is not installed")
}

fn count_in_the_panel(state: &NotchState) -> Option<String> {
    let PanelContent::Shown(panel) = &state.plugins.panel.as_ref()?.content else {
        return None;
    };
    panel.blocks.iter().find_map(|block| match block {
        Block::Rows(rows) => rows.first()?.value.clone(),
        _ => None,
    })
}

fn fetched(state: &NotchState) -> Option<String> {
    let PanelContent::Shown(panel) = &state.plugins.panel.as_ref()?.content else {
        return None;
    };
    panel.blocks.iter().find_map(|block| match block {
        Block::Rows(rows) => rows
            .iter()
            .find(|row| row.title == "granted")?
            .value
            .clone(),
        _ => None,
    })
}

fn row(state: &NotchState, title: &str) -> Option<String> {
    let PanelContent::Shown(panel) = &state.plugins.panel.as_ref()?.content else {
        return None;
    };
    panel.blocks.iter().find_map(|block| match block {
        Block::Rows(rows) => rows.iter().find(|row| row.title == title)?.value.clone(),
        _ => None,
    })
}

fn read_chosen() -> Intent {
    manage(PluginIntent::RunCommand {
        plugin: named("probe"),
        command: CommandIdentifier("folder".to_owned()),
    })
}

fn fetch() -> Intent {
    manage(PluginIntent::RunCommand {
        plugin: named("probe"),
        command: CommandIdentifier("fetch".to_owned()),
    })
}

fn counted(value: &str) -> Indicator {
    Indicator {
        label: "Tally".to_owned(),
        value: value.to_owned(),
    }
}

fn manage(intent: PluginIntent) -> Intent {
    Intent::ManagePlugin(intent)
}

fn run(command: &str) -> Intent {
    manage(PluginIntent::RunCommand {
        plugin: named("tally"),
        command: CommandIdentifier(command.to_owned()),
    })
}

fn agent() -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier("agent".to_owned()),
        display_name: "Agent".to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn session() -> Session {
    Session {
        identifier: SessionIdentifier("session".to_owned()),
        agent_identifier: AgentIdentifier("agent".to_owned()),
        status: SessionStatus::Working,
        title: None,
        branch: None,
        reason: None,
        since: EpochMilliseconds(0),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        context: Vec::new(),
        running_subagents: 0,
        steps: Vec::new(),
        output: Output::default(),
    }
}
