use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use blossom_domain::request::RequestIdentifier;

use super::*;
use crate::acting::{self, SessionCall};
use crate::adapter::{AdapterIdentifier, LaunchNumber, StopReason};
use crate::catalog::{CatalogRecord, CatalogTask};
use crate::configuration::{AdapterSource, Configuration, ConfiguredAdapter};
use crate::connection::ConnectionTask;
use crate::event::Event;
use crate::intent::Intent;
use crate::notch::Notch;
use crate::outcome::Outcome;
use crate::package::{PackageTask, PackageTrust};
use crate::ports::{
    AdapterHost, CatalogSource, ConfigurationStore, Connections, EventSink, NotSaved,
    PackageInstaller, PluginHost, StorageError, Worktrees,
};
use crate::preferences::{PreferenceChange, Preferences};
use crate::reducer::reduce;
use crate::state::{IntroductionStep, NotchState};
use crate::worktree::{MadeWorktree, WorktreeTask};

type Settings = BTreeMap<PluginIdentifier, PluginSettings>;

#[test]
fn the_plugins_the_host_finds_are_listed_while_they_load() {
    let state = apply([found(["weather", "tally"])]);

    assert_eq!(
        listed(&state.plugins.installed),
        [
            installed("tally", PluginStatus::Loading),
            installed("weather", PluginStatus::Loading),
        ]
    );
    assert!(!state.plugins.is_enabled(&identifier("tally")));
}

#[test]
fn a_described_plugin_is_loaded_and_one_that_could_not_be_says_why() {
    let state = apply([
        found(["tally", "broken"]),
        described("tally", Ok(description("Tally"))),
        described("broken", Err(PluginFailure::Incompatible(2))),
        described("unknown", Ok(description("Unknown"))),
    ]);

    assert_eq!(
        listed(&state.plugins.installed),
        [
            installed(
                "broken",
                PluginStatus::Failed(PluginFailure::Incompatible(2))
            ),
            installed(
                "tally",
                PluginStatus::Loaded(Box::new(description("Tally")))
            ),
        ]
    );
}

#[test]
fn a_plugin_is_off_until_the_user_turns_it_on() {
    let found = apply([found(["tally"])]);
    assert!(!found.plugins.is_enabled(&identifier("tally")));

    let enabled = reduce(found, manage(PluginIntent::Enable(identifier("tally"))));
    assert!(enabled.plugins.is_enabled(&identifier("tally")));

    let disabled = reduce(enabled, manage(PluginIntent::Disable(identifier("tally"))));
    assert!(!disabled.plugins.is_enabled(&identifier("tally")));
}

#[test]
fn a_plugin_that_is_not_installed_cannot_be_turned_on() {
    let state = apply([
        found(["tally"]),
        manage(PluginIntent::Enable(identifier("weather"))),
    ]);

    assert!(state.plugins.settings.is_empty());
}

#[test]
fn a_plugin_that_is_gone_keeps_only_its_settings_and_is_off() {
    let mut state = NotchState::default();
    state.plugins.settings = settings([("tally", true)]);
    state
        .plugins
        .settings
        .insert(identifier("gone"), everything_granted());

    let state = reduce(state, found(["tally"]));

    assert!(state.plugins.is_enabled(&identifier("tally")));
    assert_eq!(
        state.plugins.settings[&identifier("gone")],
        PluginSettings {
            values: everything_granted().values,
            ..PluginSettings::default()
        }
    );
}

#[test]
fn a_plugin_the_user_adds_is_on_and_takes_the_place_of_the_one_it_replaces() {
    let state = apply([
        found(["weather", "tally"]),
        described("tally", Err(PluginFailure::Exhausted)),
        manage(PluginIntent::Enable(identifier("tally"))),
        manage(PluginIntent::Disable(identifier("tally"))),
        Event::PluginReported(PluginReport::Rejected(rejection())),
        Event::PluginReported(PluginReport::Installed {
            identifier: identifier("tally"),
            description: description("Tally"),
        }),
    ]);

    assert_eq!(
        listed(&state.plugins.installed),
        [
            installed(
                "tally",
                PluginStatus::Loaded(Box::new(description("Tally")))
            ),
            installed("weather", PluginStatus::Loading),
        ]
    );
    assert_eq!(state.plugins.settings, settings([("tally", true)]));
    assert_eq!(state.plugins.rejection, None);
}

#[test]
fn a_description_that_arrives_late_does_not_replace_a_newer_one() {
    let state = apply([
        found(["tally"]),
        Event::PluginReported(PluginReport::Installed {
            identifier: identifier("tally"),
            description: description("Newer"),
        }),
        described("tally", Ok(description("Older"))),
        described("tally", Err(PluginFailure::Exhausted)),
    ]);

    assert_eq!(
        listed(&state.plugins.installed),
        [installed(
            "tally",
            PluginStatus::Loaded(Box::new(description("Newer")))
        )]
    );
}

#[test]
fn a_file_that_could_not_be_added_says_why_until_the_next_one_is_tried() {
    let rejected = apply([Event::PluginReported(PluginReport::Rejected(rejection()))]);
    assert_eq!(rejected.plugins.rejection, Some(rejection()));
    assert!(rejected.plugins.installed.is_empty());

    let retried = reduce(
        rejected,
        manage(PluginIntent::Install(PathBuf::from("/plugins/other.wasm"))),
    );
    assert_eq!(retried.plugins.rejection, None);
}

#[test]
fn removing_a_plugin_keeps_only_its_settings_and_adding_it_again_brings_it_back_off() {
    let mut state = apply([found(["tally", "weather"])]);
    state
        .plugins
        .settings
        .insert(identifier("tally"), everything_granted());

    let removal = manage(PluginIntent::Remove(identifier("tally")));
    let removed = reduce(state.clone(), removal.clone());
    assert_eq!(
        listed(&removed.plugins.installed),
        [installed("weather", PluginStatus::Loading)]
    );
    assert_eq!(
        removed.plugins.settings[&identifier("tally")],
        PluginSettings {
            values: everything_granted().values,
            ..PluginSettings::default()
        }
    );
    assert_eq!(
        tasks_after(&state, removal),
        [
            PluginTask::Remove(identifier("tally")),
            PluginTask::ForgetCredential {
                identifier: identifier("tally"),
                host: "api.example.com".to_owned(),
            },
        ]
    );

    let added_again = reduce(
        removed,
        Event::PluginReported(PluginReport::Installed {
            identifier: identifier("tally"),
            description: description_with_one_setting("Tally"),
        }),
    );
    assert_eq!(
        added_again.plugins.settings[&identifier("tally")],
        PluginSettings {
            values: [(SettingKey("unit".to_owned()), "km".to_owned())].into(),
            ..PluginSettings::default()
        }
    );
    assert!(!added_again.plugins.is_enabled(&identifier("tally")));
    assert_eq!(
        added_again.plugins.access(&identifier("tally")).hosts,
        Default::default()
    );

    let new = reduce(
        added_again,
        Event::PluginReported(PluginReport::Installed {
            identifier: identifier("weather"),
            description: description("Weather"),
        }),
    );
    assert!(new.plugins.is_enabled(&identifier("weather")));
}

#[test]
fn the_host_installs_and_removes_only_when_the_user_asks() {
    let state = apply([found(["tally"])]);
    let module = PathBuf::from("/downloads/weather.wasm");

    assert_eq!(
        tasks_after(&state, manage(PluginIntent::Install(module.clone()))),
        [PluginTask::Install(module)]
    );
    assert_eq!(
        tasks_after(&state, manage(PluginIntent::Remove(identifier("tally")))),
        [PluginTask::Remove(identifier("tally"))]
    );
    for event in [
        manage(PluginIntent::Remove(identifier("../tally"))),
        manage(PluginIntent::Enable(identifier("tally"))),
        manage(PluginIntent::Disable(identifier("tally"))),
        found(["tally"]),
        described("tally", Ok(description("Tally"))),
        Event::IntentReceived(Intent::DismissFinishedSessions),
    ] {
        assert_eq!(tasks_after(&state, event.clone()), [], "{event:?}");
    }
}

#[test]
fn the_notch_starts_the_host_with_the_stored_settings_and_saves_what_changes() {
    let store = Arc::new(Store::holding(settings([("tally", true)])));
    let host = Arc::new(RecordingHost::default());
    let notch = Notch::start(
        store.clone(),
        Arc::new(NoAdapters),
        host.clone(),
        Arc::new(NoCatalog),
        Arc::new(NoConnections),
        Arc::new(NoPackages),
        Arc::new(NoWorktrees),
    )
    .unwrap();
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observations = observed.clone();
    notch.subscribe(Box::new(move |state| {
        observations.lock().unwrap().push(state.plugins.clone());
    }));

    host.report(found(["tally", "weather"]));
    notch.send(Intent::ManagePlugin(PluginIntent::Enable(identifier(
        "weather",
    ))));
    notch.send(Intent::ManagePlugin(PluginIntent::Enable(identifier(
        "weather",
    ))));
    notch.send(Intent::ManagePlugin(PluginIntent::Remove(identifier(
        "tally",
    ))));

    assert_eq!(
        *store.saved.lock().unwrap(),
        [
            settings([("tally", true), ("weather", true)]),
            settings([("tally", false), ("weather", true)]),
        ]
    );
    assert_eq!(
        *host.performed.lock().unwrap(),
        [PluginTask::Remove(identifier("tally"))]
    );
    let last = observed.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        listed(&last.installed),
        [installed("weather", PluginStatus::Loading)]
    );
    assert!(last.is_enabled(&identifier("weather")));
}

#[test]
fn a_credential_is_kept_through_the_host_only_for_a_host_the_plugin_declares_and_never_in_the_state()
 {
    let store = Arc::new(Store::holding(settings([("linear", true)])));
    let host = Arc::new(RecordingHost::default());
    let notch = Notch::start(
        store.clone(),
        Arc::new(NoAdapters),
        host.clone(),
        Arc::new(NoCatalog),
        Arc::new(NoConnections),
        Arc::new(NoPackages),
        Arc::new(NoWorktrees),
    )
    .unwrap();
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observations = observed.clone();
    notch.subscribe(Box::new(move |state| {
        observations.lock().unwrap().push(state.plugins.clone());
    }));
    host.report(found(["linear"]));
    let mut linear = description("Linear");
    linear.credentials = vec![Credential {
        host: "api.linear.app".to_owned(),
        kind: CredentialKind::Authorization,
    }];
    host.report(described("linear", Ok(linear)));

    notch.keep_credential(
        identifier("linear"),
        "api.example.com".to_owned(),
        "lin_api_elsewhere".to_owned(),
    );
    notch.keep_credential(
        identifier("linear"),
        "api.linear.app".to_owned(),
        "two words".to_owned(),
    );
    let refused = observed.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        refused.unkept_credential,
        Some(UnkeptCredential {
            plugin: identifier("linear"),
            host: "api.linear.app".to_owned(),
        })
    );
    assert!(host.kept.lock().unwrap().is_empty());

    notch.keep_credential(
        identifier("linear"),
        "api.linear.app".to_owned(),
        "lin_api_0123".to_owned(),
    );
    let kept = observed.lock().unwrap().last().cloned().unwrap();
    assert_eq!(kept.unkept_credential, None);
    assert_eq!(
        kept.access(&identifier("linear")).credentials,
        BTreeMap::from([("api.linear.app".to_owned(), CredentialKind::Authorization)])
    );
    assert_eq!(host.kept.lock().unwrap().len(), 1);
    assert!(!format!("{kept:?}").contains("lin_api_0123"));
    assert!(!format!("{:?}", store.saved.lock().unwrap()).contains("lin_api_0123"));

    notch.send(Intent::ManagePlugin(PluginIntent::Remove(identifier(
        "linear",
    ))));
    assert!(
        host.performed
            .lock()
            .unwrap()
            .contains(&PluginTask::ForgetCredential {
                identifier: identifier("linear"),
                host: "api.linear.app".to_owned(),
            })
    );
}

#[test]
fn settings_that_cannot_be_saved_are_said_and_saved_with_the_next_change() {
    let store = Arc::new(Store::holding(settings([("tally", true)])));
    let host = Arc::new(RecordingHost::default());
    let notch = Notch::start(
        store.clone(),
        Arc::new(NoAdapters),
        host.clone(),
        Arc::new(NoCatalog),
        Arc::new(NoConnections),
        Arc::new(NoPackages),
        Arc::new(NoWorktrees),
    )
    .unwrap();
    let observed = Arc::new(Mutex::new(Vec::new()));
    let observations = observed.clone();
    notch.subscribe(Box::new(move |state| {
        observations
            .lock()
            .unwrap()
            .push(state.has_unsaved_configuration());
    }));
    host.report(found(["tally", "weather"]));

    store.refuse(true);
    notch.send(Intent::ManagePlugin(PluginIntent::Enable(identifier(
        "weather",
    ))));
    store.refuse(false);
    notch.send(Intent::ChangePreference(PreferenceChange::OpensAtLogin(
        true,
    )));

    assert_eq!(*observed.lock().unwrap(), [false, false, true, false]);
    assert_eq!(
        *store.saved.lock().unwrap(),
        [settings([("tally", true), ("weather", true)])]
    );
}

#[test]
fn every_grant_lists_the_plugins_that_hold_it_ordered_by_grant_and_by_name() {
    let asks = |hosts: &[&str], paths: &[&str]| Access {
        hosts: hosts.iter().map(|host| (*host).to_owned()).collect(),
        sends: hosts.iter().map(|host| (*host).to_owned()).collect(),
        paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        ..Access::default()
    };
    let described_with = |name: &str, display_name: &str, access: Access| {
        described(
            name,
            Ok(PluginDescription {
                asks: access,
                folders: vec![Folder {
                    name: FolderName("logs".to_owned()),
                    title: String::new(),
                }],
                ..description(display_name)
            }),
        )
    };
    let mut state = apply([
        found(["zeta", "alpha", "idle"]),
        described_with("zeta", "Beta", asks(&["api.example.com"], &["~/notes"])),
        described_with(
            "alpha",
            "Zulu",
            asks(&["api.example.com", "localhost"], &[]),
        ),
        described_with("idle", "Idle", asks(&["api.example.com"], &[])),
    ]);
    let granted =
        |hosts: &[&str], sends: &[&str], paths: &[&str], folder: Option<&str>| PluginSettings {
            is_enabled: true,
            is_alerting: false,
            granted: Access {
                hosts: hosts.iter().map(|host| (*host).to_owned()).collect(),
                sends: sends.iter().map(|host| (*host).to_owned()).collect(),
                paths: paths.iter().map(|path| (*path).to_owned()).collect(),
                folders: folder
                    .map(|path| (FolderName("logs".to_owned()), path.to_owned()))
                    .into_iter()
                    .collect(),
                ..Access::default()
            },
            values: Default::default(),
            credentials: Default::default(),
        };
    state.plugins.settings = BTreeMap::from([
        (
            identifier("zeta"),
            granted(
                &["api.example.com"],
                &[],
                &["~/notes", "~/elsewhere"],
                Some("/logs"),
            ),
        ),
        (
            identifier("alpha"),
            granted(
                &["api.example.com", "localhost"],
                &["localhost"],
                &[],
                Some("/logs"),
            ),
        ),
    ]);

    assert_eq!(
        state.plugins.grants(),
        [
            holders(
                Grant::Network("api.example.com".to_owned()),
                &["zeta", "alpha"]
            ),
            holders(Grant::Network("localhost".to_owned()), &["alpha"]),
            holders(Grant::Sending("localhost".to_owned()), &["alpha"]),
            holders(Grant::File("~/notes".to_owned()), &["zeta"]),
            holders(Grant::Folder("/logs".to_owned()), &["zeta", "alpha"]),
        ]
    );
}

fn holders(grant: Grant, plugins: &[&str]) -> GrantHolders {
    GrantHolders {
        grant,
        plugins: plugins.iter().map(|name| identifier(name)).collect(),
    }
}

#[test]
fn a_report_that_arrives_after_the_notch_is_gone_is_dropped() {
    let store = Arc::new(Store::holding(settings([("gone", true)])));
    let host = Arc::new(RecordingHost::default());
    let notch = Notch::start(
        store.clone(),
        Arc::new(NoAdapters),
        host.clone(),
        Arc::new(NoCatalog),
        Arc::new(NoConnections),
        Arc::new(NoPackages),
        Arc::new(NoWorktrees),
    )
    .unwrap();

    drop(notch);
    host.report(found(["tally"]));

    assert!(store.saved.lock().unwrap().is_empty());
}

struct Store {
    plugins: Settings,
    saved: Mutex<Vec<Settings>>,
    is_refusing: Mutex<bool>,
}

impl Store {
    fn holding(plugins: Settings) -> Self {
        Self {
            plugins,
            saved: Mutex::new(Vec::new()),
            is_refusing: Mutex::new(false),
        }
    }

    fn refuse(&self, is_refusing: bool) {
        *self.is_refusing.lock().unwrap() = is_refusing;
    }
}

impl ConfigurationStore for Store {
    fn load(&self) -> Result<Configuration, StorageError> {
        Ok(Configuration {
            plugins: self.plugins.clone(),
            ..Configuration::default()
        })
    }

    fn save_preferences(&self, _preferences: &Preferences) -> Result<(), NotSaved> {
        Ok(())
    }

    fn save_adapters(&self, _adapters: &[ConfiguredAdapter]) -> Result<(), NotSaved> {
        Ok(())
    }

    fn save_plugins(&self, settings: &Settings) -> Result<(), NotSaved> {
        if *self.is_refusing.lock().unwrap() {
            return Err(NotSaved);
        }
        self.saved.lock().unwrap().push(settings.clone());
        Ok(())
    }

    fn save_catalog(&self, _record: &CatalogRecord) -> Result<(), NotSaved> {
        Ok(())
    }

    fn save_plugin_records(
        &self,
        _records: &BTreeMap<PluginIdentifier, PluginRecord>,
    ) -> Result<(), NotSaved> {
        Ok(())
    }

    fn save_introduction(&self, _introduction: Option<IntroductionStep>) -> Result<(), NotSaved> {
        Ok(())
    }

    fn save_folders(&self, _folders: &[acting::Folder]) -> Result<(), NotSaved> {
        Ok(())
    }

    fn save_worktrees(&self, _worktrees: &[MadeWorktree]) -> Result<(), NotSaved> {
        Ok(())
    }
}

struct NoPackages;

impl PackageInstaller for NoPackages {
    fn start(&self, _sink: EventSink) {}

    fn perform(&self, _task: PackageTask) {}
}

struct NoCatalog;

impl CatalogSource for NoCatalog {
    fn start(&self, _sink: EventSink) {}

    fn perform(&self, _task: CatalogTask) {}
}

struct NoWorktrees;

impl Worktrees for NoWorktrees {
    fn start(&self, _sink: EventSink) {}

    fn perform(&self, _task: WorktreeTask) {}
}

struct NoConnections;

impl Connections for NoConnections {
    fn start(&self, _sink: EventSink) {}

    fn perform(&self, _task: ConnectionTask) {}
}

struct NoAdapters;

impl AdapterHost for NoAdapters {
    fn launch(
        &self,
        _launch_number: LaunchNumber,
        _adapter_identifier: &AdapterIdentifier,
        _source: &AdapterSource,
        _trust: &PackageTrust,
        _sink: EventSink,
    ) -> Result<(), StopReason> {
        Ok(())
    }

    fn end(&self, _launch_number: LaunchNumber) {}

    fn shut_down(&self) {}

    fn answer(&self, _request_identifier: &RequestIdentifier, _outcome: &Outcome) {}

    fn act(&self, _launch_number: LaunchNumber, _call: SessionCall) {}

    fn read_limits(
        &self,
        _launch_number: LaunchNumber,
        _agent_identifier: &blossom_domain::agent::AgentIdentifier,
    ) {
    }

    fn read_changes(&self, _launch_number: LaunchNumber, _read: &crate::changed::ChangesRead) {}

    fn schedule_limits(
        &self,
        _at: Option<blossom_domain::time::EpochMilliseconds>,
        _sink: EventSink,
    ) {
    }
}

#[derive(Default)]
struct RecordingHost {
    sink: Mutex<Option<EventSink>>,
    performed: Mutex<Vec<PluginTask>>,
    kept: Mutex<Vec<(PluginIdentifier, String, Secret)>>,
}

impl RecordingHost {
    fn report(&self, event: Event) {
        let sink = self.sink.lock().unwrap().clone().unwrap();
        sink(vec![event]);
    }
}

impl PluginHost for RecordingHost {
    fn start(&self, sink: EventSink) {
        *self.sink.lock().unwrap() = Some(sink);
    }

    fn perform(&self, task: PluginTask) {
        self.performed.lock().unwrap().push(task);
    }

    fn keep_credential(&self, plugin: &PluginIdentifier, host: &str, secret: &Secret) -> bool {
        self.kept
            .lock()
            .unwrap()
            .push((plugin.clone(), host.to_owned(), secret.clone()));
        true
    }
}

fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(NotchState::default(), reduce)
}

fn tasks_after(state: &NotchState, event: Event) -> Vec<PluginTask> {
    let next = reduce(state.clone(), event.clone());
    tasks(state, &event, &next)
}

fn found<const COUNT: usize>(identifiers: [&str; COUNT]) -> Event {
    Event::PluginReported(PluginReport::Found(
        identifiers.into_iter().map(identifier).collect(),
    ))
}

fn described(name: &str, outcome: Result<PluginDescription, PluginFailure>) -> Event {
    Event::PluginReported(PluginReport::Described {
        identifier: identifier(name),
        outcome,
    })
}

fn manage(intent: PluginIntent) -> Event {
    Event::IntentReceived(Intent::ManagePlugin(intent))
}

fn identifier(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

fn installed(name: &str, status: PluginStatus) -> (PluginIdentifier, PluginStatus) {
    (identifier(name), status)
}

fn listed(plugins: &[InstalledPlugin]) -> Vec<(PluginIdentifier, PluginStatus)> {
    plugins
        .iter()
        .map(|plugin| (plugin.identifier.clone(), plugin.status.clone()))
        .collect()
}

fn description(display_name: &str) -> PluginDescription {
    PluginDescription {
        contract_version: 1,
        asks_for_alerts: false,
        links: Default::default(),
        display_name: display_name.to_owned(),
        logo: None,
        digest: String::new(),
        contributions: Contributions::default(),
        asks: Access::default(),
        folders: Vec::new(),
        settings: Vec::new(),
        credentials: Vec::new(),
    }
}

fn description_with_one_setting(display_name: &str) -> PluginDescription {
    PluginDescription {
        settings: vec![Setting {
            key: SettingKey("unit".to_owned()),
            title: "Unit".to_owned(),
            help: None,
            default: "mi".to_owned(),
        }],
        ..description(display_name)
    }
}

fn everything_granted() -> PluginSettings {
    let host = "api.example.com".to_owned();
    PluginSettings {
        is_enabled: true,
        is_alerting: false,
        granted: Access {
            hosts: [host.clone()].into(),
            sends: [host.clone()].into(),
            paths: ["~/notes".to_owned()].into(),
            folders: [(
                FolderName("repository".to_owned()),
                "/Users/someone/code".to_owned(),
            )]
            .into(),
            sends_with_credential: [host.clone()].into(),
            ..Access::default()
        },
        values: [
            (SettingKey("unit".to_owned()), "km".to_owned()),
            (SettingKey("retired".to_owned()), "yes".to_owned()),
        ]
        .into(),
        credentials: [host].into(),
    }
}

fn rejection() -> Rejection {
    Rejection {
        file_name: "notes.txt".to_owned(),
        failure: PluginFailure::Unreadable("not a module".to_owned()),
    }
}

fn settings<const COUNT: usize>(entries: [(&str, bool); COUNT]) -> Settings {
    entries
        .into_iter()
        .map(|(name, is_enabled)| {
            let settings = PluginSettings {
                is_enabled,
                is_alerting: false,
                granted: Access::default(),
                values: Default::default(),
                credentials: Default::default(),
            };
            (identifier(name), settings)
        })
        .collect()
}
