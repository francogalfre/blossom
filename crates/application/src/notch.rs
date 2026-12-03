use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError, Weak};

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::SessionIdentifier;
use blossom_domain::time::EpochMilliseconds;

use crate::acting::{ActingState, SessionCall, remembered, session_calls};
use crate::adapter::limits::within_limits;
use crate::adapter::{
    Adapter, AdapterIdentifier, Launch, LaunchNumber, has_a_process, launches, owned_by,
};
use crate::catalog::{CatalogRecord, CatalogState, CatalogTask, catalog_tasks};
use crate::changed::{ChangesRead, change_reads};
use crate::configuration::{AdapterSource, ConfiguredAdapter};
use crate::connection::{ConnectionTask, connection_tasks};
use crate::diagnostic::{DiagnosticContext, diagnostic};
use crate::event::Event;
use crate::intent::Intent;
use crate::jump::{JumpPlan, plan_to_jump};
use crate::limits::{limit_reads, next_alarm};
use crate::outcome::{Outcome, outcomes};
use crate::package::{PackageState, PackageTask, package_tasks};
use crate::plugin::{PluginIdentifier, PluginRegistry, PluginReport, PluginTask, Secret, tasks};
use crate::ports::{
    AdapterHost, CatalogSource, ConfigurationStore, Connections, EventSink, PackageInstaller,
    PluginHost, StorageError, Terminals, Worktrees,
};
use crate::preferences::Preferences;
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::{IntroductionStep, NotchState};
use crate::worktree::{WorktreeState, WorktreeTask, kept, worktree_tasks};

pub type Observer = Box<dyn Fn(&NotchState) + Send + Sync>;

pub struct Notch {
    running: Arc<Running>,
    adapter_host: Arc<dyn AdapterHost>,
}

struct Running {
    shared: Mutex<Shared>,
    notifying: Mutex<()>,
}

struct Shared {
    state: Arc<NotchState>,
    has_news: bool,
    observers: Vec<Arc<Observer>>,
    configuration_store: Arc<dyn ConfigurationStore>,
    launch_numbers: HashMap<AdapterIdentifier, LaunchNumber>,
    issued_launch_count: u64,
    plugin_host: Arc<dyn PluginHost>,
    catalog_source: Arc<dyn CatalogSource>,
    connections: Arc<dyn Connections>,
    installer: Arc<dyn PackageInstaller>,
    worktrees: Arc<dyn Worktrees>,
    terminals: Option<Arc<dyn Terminals>>,
}

#[derive(Default)]
struct Effects {
    outcomes: Vec<(RequestIdentifier, Outcome)>,
    ends: Vec<LaunchNumber>,
    starts: Vec<Start>,
    tasks: Vec<PluginTask>,
    catalog_tasks: Vec<CatalogTask>,
    connection_tasks: Vec<ConnectionTask>,
    package_tasks: Vec<PackageTask>,
    limit_reads: Vec<(LaunchNumber, AgentIdentifier)>,
    change_reads: Vec<(LaunchNumber, ChangesRead)>,
    alarm: Option<Option<EpochMilliseconds>>,
    calls: Vec<(LaunchNumber, SessionCall)>,
    jumps: Vec<JumpPlan>,
    worktree_tasks: Vec<WorktreeTask>,
}

struct Start {
    launch_number: LaunchNumber,
    adapter_identifier: AdapterIdentifier,
    source: AdapterSource,
}

impl Effects {
    fn merge(&mut self, later: Self) {
        self.outcomes.extend(later.outcomes);
        self.ends.extend(later.ends);
        self.starts.extend(later.starts);
        self.tasks.extend(later.tasks);
        self.catalog_tasks.extend(later.catalog_tasks);
        self.connection_tasks.extend(later.connection_tasks);
        self.package_tasks.extend(later.package_tasks);
        self.limit_reads.extend(later.limit_reads);
        self.change_reads.extend(later.change_reads);
        self.alarm = later.alarm.or(self.alarm);
        self.calls.extend(later.calls);
        self.jumps.extend(later.jumps);
        self.worktree_tasks.extend(later.worktree_tasks);
    }
}

impl Notch {
    pub fn start(
        configuration_store: Arc<dyn ConfigurationStore>,
        adapter_host: Arc<dyn AdapterHost>,
        plugin_host: Arc<dyn PluginHost>,
        catalog_source: Arc<dyn CatalogSource>,
        connections: Arc<dyn Connections>,
        installer: Arc<dyn PackageInstaller>,
        worktrees: Arc<dyn Worktrees>,
    ) -> Result<Self, StorageError> {
        let configuration = configuration_store.load()?;
        let introduction = configuration
            .introduction
            .or(configuration.is_new.then_some(IntroductionStep::Welcome));
        let has_unsaved_preferences = configuration.is_new
            && !save_the_preferences(
                configuration_store.as_ref(),
                &configuration.preferences,
                introduction,
            );
        let adapters: Vec<Adapter> = (1..)
            .zip(configuration.adapters)
            .map(|(number, configured)| Adapter::new(number, configured))
            .collect();
        let mut shared = Shared {
            state: Arc::new(NotchState {
                preferences: configuration.preferences,
                minted_adapter_count: u64::try_from(adapters.len()).unwrap_or(u64::MAX),
                adapters,
                has_unsaved_preferences,
                introduction,
                plugins: PluginRegistry {
                    settings: configuration.plugins,
                    records: configuration.plugin_records,
                    revoked: configuration.catalog.revoked,
                    ..PluginRegistry::default()
                },
                catalog: CatalogState {
                    sequence: configuration.catalog.sequence,
                    digest: configuration.catalog.digest,
                    ..CatalogState::default()
                },
                packages: PackageState {
                    installed: configuration.catalog.installed,
                    ..PackageState::default()
                },
                acting: ActingState {
                    folders: remembered(configuration.folders),
                    ..ActingState::default()
                },
                worktrees: WorktreeState {
                    made: kept(configuration.worktrees),
                    ..WorktreeState::default()
                },
                ..NotchState::default()
            }),
            has_news: false,
            observers: Vec::new(),
            configuration_store,
            launch_numbers: HashMap::new(),
            issued_launch_count: 0,
            plugin_host: Arc::clone(&plugin_host),
            catalog_source: Arc::clone(&catalog_source),
            connections: Arc::clone(&connections),
            installer: Arc::clone(&installer),
            worktrees: Arc::clone(&worktrees),
            terminals: None,
        };
        let effects = shared.launch_what_changed(&[]);
        let notch = Self {
            running: Arc::new(Running {
                shared: Mutex::new(shared),
                notifying: Mutex::new(()),
            }),
            adapter_host,
        };
        installer.start(weak_sink(&notch.running, &notch.adapter_host));
        perform(&notch.running, &notch.adapter_host, effects);
        plugin_host.start(weak_sink(&notch.running, &notch.adapter_host));
        catalog_source.start(weak_sink(&notch.running, &notch.adapter_host));
        connections.start(weak_sink(&notch.running, &notch.adapter_host));
        worktrees.start(weak_sink(&notch.running, &notch.adapter_host));
        Ok(notch)
    }

    pub fn subscribe(&self, observer: Observer) {
        {
            let mut shared = lock(&self.running);
            shared.observers.push(Arc::new(observer));
            shared.has_news = true;
        }
        notify(&self.running);
    }

    pub fn send(&self, intent: Intent) {
        handle(
            &self.running,
            &self.adapter_host,
            Event::IntentReceived(intent),
        );
    }

    pub fn jump_with(&self, terminals: Arc<dyn Terminals>) {
        lock(&self.running).terminals = Some(terminals);
    }

    pub fn keep_credential(&self, plugin: PluginIdentifier, host: String, secret: String) {
        let (is_declared, plugin_host) = {
            let shared = lock(&self.running);
            let is_declared = shared.state.plugins.declares_credential(&plugin, &host);
            (is_declared, Arc::clone(&shared.plugin_host))
        };
        let is_kept = is_declared
            && Secret::new(secret)
                .is_some_and(|secret| plugin_host.keep_credential(&plugin, &host, &secret));
        handle(
            &self.running,
            &self.adapter_host,
            Event::PluginReported(PluginReport::CredentialKept {
                identifier: plugin,
                host,
                is_kept,
            }),
        );
    }

    pub fn report(&self, signal: Signal) {
        handle(
            &self.running,
            &self.adapter_host,
            Event::SignalReceived(signal),
        );
    }

    pub fn diagnostic(&self, context: &DiagnosticContext) -> String {
        let state = Arc::clone(&lock(&self.running).state);
        diagnostic(&state, context)
    }

    pub fn shut_down(&self) {
        lock(&self.running).launch_numbers.clear();
        self.adapter_host.shut_down();
    }
}

impl Shared {
    fn apply(&mut self, event: Event) -> Effects {
        let previous_state = self.state.clone();
        let has_the_alarm_rung = matches!(event, Event::SignalReceived(Signal::AlarmRang { .. }));
        self.advance(event.clone());
        self.save_what_changed(&previous_state);
        let alarm = next_alarm(&self.state);
        Effects {
            limit_reads: self.limit_reads(&previous_state),
            change_reads: self.change_reads(&previous_state),
            alarm: (has_the_alarm_rung || alarm != next_alarm(&previous_state)).then_some(alarm),
            outcomes: outcomes(&previous_state.requests, &event, &self.state),
            tasks: tasks(&previous_state, &event, &self.state),
            catalog_tasks: catalog_tasks(&previous_state, &event, &self.state),
            connection_tasks: connection_tasks(&previous_state, &event, &self.state),
            package_tasks: package_tasks(&previous_state, &event, &self.state),
            calls: session_calls(&previous_state, &self.state)
                .into_iter()
                .filter_map(|(adapter_identifier, call)| {
                    let launch_number = self.launch_numbers.get(&adapter_identifier)?;
                    Some((*launch_number, call))
                })
                .collect(),
            jumps: plan_to_jump(&event, &self.state).into_iter().collect(),
            worktree_tasks: worktree_tasks(&previous_state, &self.state),
            ..self.launch_what_changed(&previous_state.adapters)
        }
    }

    fn save_what_changed(&mut self, previous: &NotchState) {
        let configured = configured(&self.state.adapters);
        let have_preferences_changed = self.state.preferences != previous.preferences
            || self.state.introduction != previous.introduction;
        let have_adapters_changed = configured != self::configured(&previous.adapters);
        let have_plugins_changed = self.state.plugins.settings != previous.plugins.settings;
        let have_records_changed = self.state.plugins.records != previous.plugins.records;
        let catalog = record(&self.state);
        let has_catalog_changed = catalog != record(previous);
        if self.state.acting.folders != previous.acting.folders {
            let _ = self
                .configuration_store
                .save_folders(&self.state.acting.folders);
        }
        if self.state.worktrees.made != previous.worktrees.made {
            let _ = self
                .configuration_store
                .save_worktrees(&self.state.worktrees.made);
        }
        if !have_preferences_changed
            && !have_adapters_changed
            && !have_plugins_changed
            && !has_catalog_changed
            && !have_records_changed
        {
            return;
        }
        let mut has_unsaved_preferences = self.state.has_unsaved_preferences;
        let mut has_unsaved_adapters = self.state.has_unsaved_adapters;
        let mut has_unsaved_plugins = self.state.has_unsaved_plugins;
        if have_preferences_changed || has_unsaved_preferences {
            has_unsaved_preferences = !save_the_preferences(
                self.configuration_store.as_ref(),
                &self.state.preferences,
                self.state.introduction,
            );
        }
        if have_adapters_changed || has_unsaved_adapters {
            has_unsaved_adapters = self.configuration_store.save_adapters(&configured).is_err();
        }
        if have_plugins_changed || has_catalog_changed || has_unsaved_plugins {
            let are_plugins_saved = self
                .configuration_store
                .save_plugins(&self.state.plugins.settings)
                .is_ok();
            let is_catalog_saved = self.configuration_store.save_catalog(&catalog).is_ok();
            has_unsaved_plugins = !are_plugins_saved || !is_catalog_saved;
        }
        if have_records_changed || has_unsaved_plugins {
            let are_records_saved = self
                .configuration_store
                .save_plugin_records(&self.state.plugins.records)
                .is_ok();
            has_unsaved_plugins = has_unsaved_plugins || !are_records_saved;
        }
        self.advance(Event::ConfigurationSaveEnded {
            has_unsaved_preferences,
            has_unsaved_adapters,
            has_unsaved_plugins,
        });
    }

    fn advance(&mut self, event: Event) {
        let state = Arc::make_mut(&mut self.state);
        *state = reduce(std::mem::take(state), event);
        self.has_news = true;
    }

    fn take_news(&mut self) -> Option<(Arc<NotchState>, Vec<Arc<Observer>>)> {
        if !self.has_news {
            return None;
        }
        self.has_news = false;
        Some((Arc::clone(&self.state), self.observers.clone()))
    }

    fn apply_from(
        &mut self,
        adapter_identifier: &AdapterIdentifier,
        launch_number: LaunchNumber,
        events: Vec<Event>,
    ) -> Effects {
        let mut effects = Effects::default();
        for event in events {
            let is_a_withdrawal = matches!(event, Event::RequestWithdrawn(_));
            let is_heard = is_a_withdrawal || self.is_current(adapter_identifier, launch_number);
            if let Some(event) = owned_by(adapter_identifier, event).filter(|_| is_heard) {
                let event = within_limits(&self.state, adapter_identifier, event);
                effects.merge(self.apply(event));
            }
        }
        effects
    }

    fn limit_reads(&self, previous: &NotchState) -> Vec<(LaunchNumber, AgentIdentifier)> {
        limit_reads(previous, &self.state)
            .into_iter()
            .filter_map(|agent_identifier| {
                let adapter = self
                    .state
                    .adapters
                    .iter()
                    .find(|adapter| adapter.agent_identifiers.contains(&agent_identifier))?;
                let launch_number = self.launch_numbers.get(&adapter.identifier)?;
                let announced = agent_identifier
                    .0
                    .strip_prefix(&format!("{}/", adapter.identifier.0))?;
                Some((*launch_number, AgentIdentifier(announced.to_owned())))
            })
            .collect()
    }

    fn change_reads(&self, previous: &NotchState) -> Vec<(LaunchNumber, ChangesRead)> {
        change_reads(previous, &self.state)
            .into_iter()
            .filter_map(|read| {
                let adapter = self.state.adapters.iter().find(|adapter| {
                    adapter
                        .session_identifiers
                        .contains(&read.session_identifier)
                })?;
                let launch_number = self.launch_numbers.get(&adapter.identifier)?;
                let announced = read
                    .session_identifier
                    .0
                    .strip_prefix(&format!("{}/", adapter.identifier.0))?;
                Some((
                    *launch_number,
                    ChangesRead {
                        session_identifier: SessionIdentifier(announced.to_owned()),
                        since: read.since,
                    },
                ))
            })
            .collect()
    }

    fn is_current(
        &self,
        adapter_identifier: &AdapterIdentifier,
        launch_number: LaunchNumber,
    ) -> bool {
        self.launch_numbers.get(adapter_identifier) == Some(&launch_number)
    }

    fn launch_what_changed(&mut self, previous_adapters: &[Adapter]) -> Effects {
        let mut effects = Effects::default();
        for launch in launches(previous_adapters, &self.state.adapters) {
            match launch {
                Launch::End(adapter_identifier) => {
                    effects
                        .ends
                        .extend(self.launch_numbers.remove(&adapter_identifier));
                }
                Launch::Start {
                    adapter_identifier,
                    source,
                } => {
                    self.issued_launch_count += 1;
                    let launch_number = LaunchNumber(self.issued_launch_count);
                    self.launch_numbers
                        .insert(adapter_identifier.clone(), launch_number);
                    effects.starts.push(Start {
                        launch_number,
                        adapter_identifier,
                        source,
                    });
                }
            }
        }
        let adapters = &self.state.adapters;
        self.launch_numbers
            .retain(|adapter_identifier, _| has_a_process(adapters, adapter_identifier));
        effects
    }
}

fn save_the_preferences(
    configuration_store: &dyn ConfigurationStore,
    preferences: &Preferences,
    introduction: Option<IntroductionStep>,
) -> bool {
    let are_preferences_saved = configuration_store.save_preferences(preferences).is_ok();
    let is_introduction_saved = configuration_store.save_introduction(introduction).is_ok();
    are_preferences_saved && is_introduction_saved
}

fn record(state: &NotchState) -> CatalogRecord {
    CatalogRecord {
        sequence: state.catalog.sequence,
        digest: state.catalog.digest.clone(),
        revoked: state.plugins.revoked.clone(),
        installed: state.packages.installed.clone(),
    }
}

fn handle(running: &Arc<Running>, adapter_host: &Arc<dyn AdapterHost>, event: Event) {
    let effects = lock(running).apply(event);
    perform(running, adapter_host, effects);
}

fn perform(running: &Arc<Running>, adapter_host: &Arc<dyn AdapterHost>, effects: Effects) {
    for (request_identifier, outcome) in effects.outcomes {
        adapter_host.answer(&request_identifier, &outcome);
    }
    for (launch_number, call) in effects.calls {
        adapter_host.act(launch_number, call);
    }
    for launch_number in effects.ends {
        adapter_host.end(launch_number);
    }
    for start in effects.starts {
        launch(running, adapter_host, start);
    }
    for (launch_number, agent_identifier) in effects.limit_reads {
        adapter_host.read_limits(launch_number, &agent_identifier);
    }
    for (launch_number, read) in effects.change_reads {
        adapter_host.read_changes(launch_number, &read);
    }
    if let Some(at) = effects.alarm {
        adapter_host.schedule_limits(at, weak_sink(running, adapter_host));
    }
    if !effects.tasks.is_empty() {
        let plugin_host = Arc::clone(&lock(running).plugin_host);
        for task in effects.tasks {
            plugin_host.perform(task);
        }
    }
    if !effects.catalog_tasks.is_empty() {
        let catalog_source = Arc::clone(&lock(running).catalog_source);
        for task in effects.catalog_tasks {
            catalog_source.perform(task);
        }
    }
    if !effects.connection_tasks.is_empty() {
        let connections = Arc::clone(&lock(running).connections);
        for task in effects.connection_tasks {
            connections.perform(task);
        }
    }
    if !effects.jumps.is_empty() {
        let terminals = lock(running).terminals.clone();
        for plan in effects.jumps {
            if let Some(terminals) = &terminals {
                terminals.jump(&plan);
            }
        }
    }
    if !effects.package_tasks.is_empty() {
        let installer = Arc::clone(&lock(running).installer);
        for task in effects.package_tasks {
            installer.perform(task);
        }
    }
    if !effects.worktree_tasks.is_empty() {
        let worktrees = Arc::clone(&lock(running).worktrees);
        for task in effects.worktree_tasks {
            worktrees.perform(task);
        }
    }
    notify(running);
}

fn notify(running: &Running) {
    loop {
        let token = match running.notifying.try_lock() {
            Ok(token) => token,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        loop {
            let news = lock(running).take_news();
            let Some((state, observers)) = news else {
                break;
            };
            for observer in &observers {
                observer(&state);
            }
        }
        drop(token);
        let has_news = lock(running).has_news;
        if !has_news {
            return;
        }
    }
}

fn weak_sink(running: &Arc<Running>, adapter_host: &Arc<dyn AdapterHost>) -> EventSink {
    let running: Weak<Running> = Arc::downgrade(running);
    let adapter_host = Arc::clone(adapter_host);
    Arc::new(move |events| {
        if let Some(running) = running.upgrade() {
            for event in events {
                handle(&running, &adapter_host, event);
            }
        }
    })
}

fn launch(running: &Arc<Running>, adapter_host: &Arc<dyn AdapterHost>, start: Start) {
    let sink: EventSink = {
        let running = Arc::clone(running);
        let adapter_host = Arc::clone(adapter_host);
        let adapter_identifier = start.adapter_identifier.clone();
        Arc::new(move |events| {
            let effects =
                lock(&running).apply_from(&adapter_identifier, start.launch_number, events);
            perform(&running, &adapter_host, effects);
        })
    };
    let trust = lock(running).state.package_trust();
    let launched = adapter_host.launch(
        start.launch_number,
        &start.adapter_identifier,
        &start.source,
        &trust,
        sink,
    );
    match launched {
        Ok(()) => {
            let was_ended_meanwhile =
                !lock(running).is_current(&start.adapter_identifier, start.launch_number);
            if was_ended_meanwhile {
                adapter_host.end(start.launch_number);
            }
        }
        Err(reason) => {
            let stopped = Event::AdapterStopped {
                adapter_identifier: start.adapter_identifier.clone(),
                reason,
            };
            let effects = lock(running).apply_from(
                &start.adapter_identifier,
                start.launch_number,
                vec![stopped],
            );
            perform(running, adapter_host, effects);
        }
    }
}

fn configured(adapters: &[Adapter]) -> Vec<ConfiguredAdapter> {
    adapters.iter().map(Adapter::configured).collect()
}

fn lock(running: &Running) -> MutexGuard<'_, Shared> {
    running
        .shared
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
    use blossom_domain::logo::Logo;
    use blossom_domain::request::{
        Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
        Request, RequestKind,
    };
    use blossom_domain::session::{Changes, Output, Session, SessionIdentifier, SessionStatus};
    use blossom_domain::time::EpochMilliseconds;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::acting::{ActingIntent, Capabilities};
    use crate::adapter::limits::{MOST_PENDING_REQUESTS, MOST_SESSIONS};
    use crate::adapter::{AdapterActivity, AdapterSummary, StopReason};
    use std::collections::BTreeMap;

    use crate::acting::Folder;
    use crate::configuration::{AdapterCommand, Configuration};
    use crate::connection::{ConnectionReport, Hooks, IncludedAdapter, Installation};
    use crate::limits::LimitsSource;
    use crate::package::PackageTrust;
    use crate::plugin::{
        Access, Capability, Contributions, PluginDescription, PluginIdentifier, PluginIntent,
        PluginRecord, PluginReport, PluginSettings,
    };
    use crate::ports::NotSaved;
    use crate::preferences::{Accent, PreferenceChange, Preferences, Scheme};
    use crate::state::PendingRequest;
    use crate::worktree::MadeWorktree;

    type Answer = (RequestIdentifier, Outcome);

    const BROKEN: &str = "broken";
    const PATIENCE: Duration = Duration::from_secs(5);

    struct RecordingStore {
        adapters: Vec<ConfiguredAdapter>,
        is_new: bool,
        introduction: Option<IntroductionStep>,
        saved_preferences: Mutex<Vec<Preferences>>,
        saved_adapters: Mutex<Vec<Vec<ConfiguredAdapter>>>,
        saved_plugins: Mutex<Vec<BTreeMap<PluginIdentifier, PluginSettings>>>,
        saved_introductions: Mutex<Vec<Option<IntroductionStep>>>,
        refused: Mutex<Vec<&'static str>>,
    }

    impl RecordingStore {
        fn with(adapters: &[ConfiguredAdapter]) -> Arc<Self> {
            Arc::new(Self {
                adapters: adapters.to_vec(),
                is_new: false,
                introduction: None,
                saved_preferences: Mutex::default(),
                saved_adapters: Mutex::default(),
                saved_plugins: Mutex::default(),
                saved_introductions: Mutex::default(),
                refused: Mutex::default(),
            })
        }

        fn without_a_configuration(refused: &[&'static str]) -> Arc<Self> {
            Arc::new(Self {
                is_new: true,
                refused: Mutex::new(refused.to_vec()),
                ..Arc::into_inner(Self::with(&[])).unwrap()
            })
        }

        fn introducing_at(
            adapters: &[ConfiguredAdapter],
            introduction: Option<IntroductionStep>,
        ) -> Arc<Self> {
            Arc::new(Self {
                introduction,
                ..Arc::into_inner(Self::with(adapters)).unwrap()
            })
        }

        fn last_introduction(&self) -> Option<IntroductionStep> {
            *self.saved_introductions.lock().unwrap().last().unwrap()
        }

        fn refuse(&self, parts: &[&'static str]) {
            *self.refused.lock().unwrap() = parts.to_vec();
        }

        fn saved(&self, part: &str) -> Result<(), NotSaved> {
            if self.refused.lock().unwrap().contains(&part) {
                Err(NotSaved)
            } else {
                Ok(())
            }
        }
    }

    impl ConfigurationStore for RecordingStore {
        fn load(&self) -> Result<Configuration, StorageError> {
            Ok(Configuration {
                adapters: self.adapters.clone(),
                preferences: dark_preferences(),
                is_new: self.is_new,
                plugins: BTreeMap::new(),
                plugin_records: BTreeMap::new(),
                catalog: CatalogRecord::default(),
                introduction: self.introduction,
                folders: Vec::new(),
                worktrees: Vec::new(),
            })
        }

        fn save_preferences(&self, preferences: &Preferences) -> Result<(), NotSaved> {
            self.saved("preferences")?;
            self.saved_preferences
                .lock()
                .unwrap()
                .push(preferences.clone());
            Ok(())
        }

        fn save_adapters(&self, adapters: &[ConfiguredAdapter]) -> Result<(), NotSaved> {
            self.saved("adapters")?;
            self.saved_adapters.lock().unwrap().push(adapters.to_vec());
            Ok(())
        }

        fn save_plugins(
            &self,
            settings: &BTreeMap<PluginIdentifier, PluginSettings>,
        ) -> Result<(), NotSaved> {
            self.saved("plugins")?;
            self.saved_plugins.lock().unwrap().push(settings.clone());
            Ok(())
        }

        fn save_catalog(&self, _record: &CatalogRecord) -> Result<(), NotSaved> {
            self.saved("catalog")
        }

        fn save_plugin_records(
            &self,
            _records: &BTreeMap<PluginIdentifier, PluginRecord>,
        ) -> Result<(), NotSaved> {
            self.saved("records")
        }

        fn save_introduction(
            &self,
            introduction: Option<IntroductionStep>,
        ) -> Result<(), NotSaved> {
            self.saved("introduction")?;
            self.saved_introductions.lock().unwrap().push(introduction);
            Ok(())
        }

        fn save_folders(&self, _folders: &[Folder]) -> Result<(), NotSaved> {
            self.saved("folders")
        }

        fn save_worktrees(&self, _worktrees: &[MadeWorktree]) -> Result<(), NotSaved> {
            self.saved("worktrees")
        }
    }

    #[derive(Default)]
    struct RecordingPlugins {
        sink: Mutex<Option<EventSink>>,
    }

    impl PluginHost for RecordingPlugins {
        fn start(&self, sink: EventSink) {
            *self.sink.lock().unwrap() = Some(sink);
        }

        fn perform(&self, _task: PluginTask) {}

        fn keep_credential(
            &self,
            _plugin: &PluginIdentifier,
            _host: &str,
            _secret: &Secret,
        ) -> bool {
            false
        }
    }

    struct NoPlugins;

    impl PluginHost for NoPlugins {
        fn start(&self, _sink: EventSink) {}

        fn perform(&self, _task: PluginTask) {}

        fn keep_credential(
            &self,
            _plugin: &PluginIdentifier,
            _host: &str,
            _secret: &Secret,
        ) -> bool {
            false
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

    #[derive(Default)]
    struct FindingClaudeCode {
        performed: Mutex<Vec<ConnectionTask>>,
    }

    impl Connections for FindingClaudeCode {
        fn start(&self, sink: EventSink) {
            sink(vec![Event::ConnectionReported(
                ConnectionReport::Inspected {
                    adapter: IncludedAdapter::Claude,
                    installation: Installation::Found,
                    hooks: Hooks::Absent,
                },
            )]);
        }

        fn perform(&self, task: ConnectionTask) {
            self.performed.lock().unwrap().push(task);
        }
    }

    #[derive(Default)]
    struct RecordingHost {
        sinks: Mutex<Vec<EventSink>>,
        calls: Mutex<Vec<String>>,
        answers: Mutex<Vec<Answer>>,
    }

    impl RecordingHost {
        fn sink(&self, launch: usize) -> impl Fn(Event) + use<> {
            let sink = self.sinks.lock().unwrap()[launch].clone();
            move |event| sink(vec![event])
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }

        fn record(&self, call: String) {
            self.calls.lock().unwrap().push(call);
        }
    }

    impl AdapterHost for RecordingHost {
        fn launch(
            &self,
            launch_number: LaunchNumber,
            adapter_identifier: &AdapterIdentifier,
            source: &AdapterSource,
            _trust: &PackageTrust,
            sink: EventSink,
        ) -> Result<(), StopReason> {
            self.record(format!(
                "launch {} of {}: {}",
                launch_number.0,
                adapter_identifier.0,
                source.line()
            ));
            if source.line() == BROKEN {
                return Err(StopReason::CommandNotFound);
            }
            self.sinks.lock().unwrap().push(sink);
            Ok(())
        }

        fn end(&self, launch_number: LaunchNumber) {
            self.record(format!("end launch {}", launch_number.0));
        }

        fn shut_down(&self) {
            self.record("shut down".to_owned());
        }

        fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome) {
            self.record(format!("answer {}", request_identifier.0));
            self.answers
                .lock()
                .unwrap()
                .push((request_identifier.clone(), outcome.clone()));
        }

        fn act(&self, launch_number: LaunchNumber, call: SessionCall) {
            self.record(format!("act on launch {}: {call:?}", launch_number.0));
        }

        fn read_limits(&self, launch_number: LaunchNumber, agent_identifier: &AgentIdentifier) {
            self.record(format!(
                "read the limits of {} on launch {}",
                agent_identifier.0, launch_number.0
            ));
        }

        fn read_changes(&self, launch_number: LaunchNumber, read: &ChangesRead) {
            self.record(format!(
                "read the changes of {} since {} on launch {}",
                read.session_identifier.0, read.since.0, launch_number.0
            ));
        }

        fn schedule_limits(&self, at: Option<EpochMilliseconds>, _sink: EventSink) {
            self.record(format!("alarm at {:?}", at.map(|at| at.0)));
        }
    }

    #[test]
    fn a_command_line_is_asked_for_limits_only_once_the_user_allows_it() {
        let (notch, host, sink) = notch_with_a_session();
        sink(announced("Agent"));
        sink(Event::LimitsOffered {
            agent_identifier: AgentIdentifier("agent".to_owned()),
            source: LimitsSource::Command,
        });
        notch.send(Intent::OpenPeek);
        notch.report(Signal::AlarmRang {
            at: EpochMilliseconds(1),
        });

        let is_a_read = |call: &String| call.starts_with("read the limits");
        assert!(!host.calls().iter().any(is_a_read));

        notch.send(Intent::ChangePreference(
            PreferenceChange::AsksCommandLinesForLimits(true),
        ));
        assert_eq!(host.calls().last(), Some(&"alarm at Some(0)".to_owned()));
        notch.report(Signal::AlarmRang {
            at: EpochMilliseconds(1),
        });
        assert_eq!(
            host.calls()
                .into_iter()
                .filter(is_a_read)
                .collect::<Vec<_>>(),
            ["read the limits of agent on launch 1"]
        );
    }

    #[test]
    fn a_turn_that_ends_asks_its_adapter_what_changed_and_the_answer_reaches_the_session() {
        let (notch, host, sink) = notch_with_a_session();
        sink(Event::ChangesOffered {
            agent_identifier: AgentIdentifier("agent".to_owned()),
        });
        sink(updated("session", SessionStatus::Completed));
        sink(Event::ChangesRead {
            session_identifier: SessionIdentifier("session".to_owned()),
            changes: Some(Changes::new(Vec::new(), 2, 5, 1, None)),
        });

        assert!(
            host.calls()
                .contains(&"read the changes of session since 0 on launch 1".to_owned())
        );
        let state = Arc::clone(&lock(&notch.running).state);
        let changes = state
            .session(&SessionIdentifier("1/session".to_owned()))
            .and_then(|session| session.changes.clone());
        assert_eq!(changes.map(|changes| changes.file_count()), Some(2));
    }

    #[test]
    fn resolving_a_request_answers_the_adapter_host() {
        let (notch, host, sink) = notch_with_a_session();
        sink(Event::RequestRaised(request("tests")));
        sink(Event::RequestRaised(request("deploy")));

        notch.send(resolve("tests", "postpone"));
        notch.send(resolve("unknown", "allow"));
        assert!(host.answers.lock().unwrap().is_empty());

        notch.send(resolve("tests", "allow"));
        assert_eq!(*host.answers.lock().unwrap(), [selected("tests")]);

        notch.send(resolve("deploy", "allow"));
        assert_eq!(
            *host.answers.lock().unwrap(),
            [selected("tests"), selected("deploy")]
        );
    }

    #[test]
    fn a_reply_reaches_the_launch_of_its_adapter_once_acting_is_on_and_saved() {
        let store = RecordingStore::with(&[adapter("fake", true)]);
        let host = Arc::new(RecordingHost::default());
        let notch = Notch::start(
            store.clone(),
            host.clone(),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        let sink = host.sink(0);
        connect(&sink);
        sink(Event::CapabilitiesDeclared {
            agent_identifier: AgentIdentifier("agent".to_owned()),
            capabilities: Capabilities {
                can_prompt: true,
                ..Capabilities::default()
            },
        });
        sink(started("session"));
        sink(claimed("session"));
        sink(updated("session", SessionStatus::Completed));
        let reply = || {
            Intent::Act(ActingIntent::Reply {
                session_identifier: SessionIdentifier("1/session".to_owned()),
                prompt: "Run the tests".to_owned(),
            })
        };
        notch.send(reply());
        assert_eq!(host.calls(), ["launch 1 of 1: fake"]);

        notch.send(Intent::Act(ActingIntent::Allow {
            agent_identifier: AgentIdentifier("1/agent".to_owned()),
            is_allowed: true,
        }));
        notch.send(reply());

        assert_eq!(
            host.calls(),
            [
                "launch 1 of 1: fake",
                r#"act on launch 1: Prompt { action_identifier: ActionIdentifier(1), session_identifier: "session", prompt: Prompt("Run the tests") }"#
            ]
        );
        assert_eq!(
            *store.saved_adapters.lock().unwrap(),
            [vec![ConfiguredAdapter {
                acting_agents: vec![AgentIdentifier("agent".to_owned())],
                ..adapter("fake", true)
            }]]
        );
    }

    #[test]
    fn a_request_is_cancelled_when_its_session_closes_and_not_when_it_is_dismissed() {
        let (notch, host, sink) = notch_with_a_session();
        sink(Event::RequestRaised(request("tests")));
        sink(Event::SessionUpdated {
            session_identifier: SessionIdentifier("session".to_owned()),
            status: SessionStatus::Failed,
            reason: None,
            at: EpochMilliseconds(0),
        });
        assert!(host.answers.lock().unwrap().is_empty());

        notch.send(Intent::DismissFinishedSessions);
        assert!(host.answers.lock().unwrap().is_empty());

        sink(Event::SessionClosed(SessionIdentifier(
            "session".to_owned(),
        )));
        assert_eq!(*host.answers.lock().unwrap(), [cancelled("tests")]);

        sink(Event::RequestRaised(request("deploy")));
        assert_eq!(
            *host.answers.lock().unwrap(),
            [cancelled("tests"), cancelled("deploy")]
        );
    }

    #[test]
    fn a_request_of_a_dismissed_session_is_not_answered_for_the_user() {
        let (notch, host, sink) = notch_with_a_session();
        sink(Event::SessionUpdated {
            session_identifier: SessionIdentifier("session".to_owned()),
            status: SessionStatus::Failed,
            reason: None,
            at: EpochMilliseconds(0),
        });
        notch.send(Intent::DismissFinishedSessions);

        sink(Event::RequestRaised(request("tests")));
        assert!(host.answers.lock().unwrap().is_empty());

        notch.send(resolve("tests", "allow"));
        assert_eq!(*host.answers.lock().unwrap(), [selected("tests")]);
    }

    #[test]
    fn a_grant_cut_to_what_the_manifest_asks_is_saved() {
        let store = RecordingStore::with(&[]);
        let plugins = Arc::new(RecordingPlugins::default());
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            plugins.clone(),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        let sink = plugins.sink.lock().unwrap().clone().unwrap();
        let weather = PluginIdentifier("weather".to_owned());
        let describe = |hosts: &[&str]| {
            sink(vec![
                Event::PluginReported(PluginReport::Found(vec![weather.clone()])),
                Event::PluginReported(PluginReport::Described {
                    identifier: weather.clone(),
                    outcome: Ok(PluginDescription {
                        contract_version: 1,
                        asks_for_alerts: false,
                        links: Default::default(),
                        display_name: "Weather".to_owned(),
                        logo: None,
                        digest: String::new(),
                        contributions: Contributions::default(),
                        asks: Access {
                            hosts: hosts.iter().map(|host| (*host).to_owned()).collect(),
                            paths: Default::default(),
                            folders: Default::default(),
                            settings: Default::default(),
                            sends: Default::default(),
                            sends_with_credential: Default::default(),
                            credentials: Default::default(),
                        },
                        folders: Vec::new(),
                        settings: Vec::new(),
                        credentials: Vec::new(),
                    }),
                }),
            ]);
        };
        describe(&["api.example.com", "internal.example.com"]);
        notch.send(Intent::ManagePlugin(PluginIntent::Grant {
            plugin: weather.clone(),
            capability: Capability::Network,
        }));

        describe(&["api.example.com"]);

        let saved = store.saved_plugins.lock().unwrap();
        assert_eq!(
            saved
                .last()
                .map(|settings| &settings[&weather].granted.hosts),
            Some(&["api.example.com".to_owned()].into_iter().collect())
        );
    }

    #[test]
    fn a_changed_preference_is_saved_and_observed() {
        let store = RecordingStore::with(&[adapter("fake", true)]);
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        let observed = Arc::new(Mutex::new(Vec::new()));
        let observations = observed.clone();
        notch.subscribe(Box::new(move |state| {
            observations.lock().unwrap().push(state.preferences.clone());
        }));
        let sky = Intent::ChangePreference(PreferenceChange::Accent(Accent::Sky));
        let dark_and_sky = Preferences {
            accent: Accent::Sky,
            ..dark_preferences()
        };

        notch.send(sky.clone());
        notch.send(sky);
        notch.send(Intent::DismissFinishedSessions);

        assert_eq!(
            store.saved_preferences.lock().unwrap().as_slice(),
            std::slice::from_ref(&dark_and_sky)
        );
        assert!(store.saved_adapters.lock().unwrap().is_empty());
        assert_eq!(
            *observed.lock().unwrap(),
            [
                dark_preferences(),
                dark_and_sky.clone(),
                dark_and_sky.clone(),
                dark_and_sky
            ]
        );
    }

    #[test]
    fn an_observer_may_send_an_intent_back_into_the_notch() {
        let (finished, has_finished) = mpsc::channel();
        thread::spawn(move || {
            let notch = Arc::new(
                Notch::start(
                    RecordingStore::with(&[]),
                    Arc::new(RecordingHost::default()),
                    Arc::new(NoPlugins),
                    Arc::new(NoCatalog),
                    Arc::new(NoConnections),
                    Arc::new(NoPackages),
                    Arc::new(NoWorktrees),
                )
                .unwrap(),
            );
            let reentering = Arc::downgrade(&notch);
            notch.subscribe(Box::new(move |state| {
                if state.preferences.accent == Accent::Sky
                    && let Some(notch) = reentering.upgrade()
                {
                    notch.send(accent(Accent::Violet));
                }
            }));

            notch.send(accent(Accent::Sky));

            let _ = finished.send(lock(&notch.running).state.preferences.accent);
        });

        assert_eq!(has_finished.recv_timeout(PATIENCE), Ok(Accent::Violet));
    }

    #[test]
    fn a_slow_observer_holds_neither_the_state_nor_another_thread() {
        let notch = Arc::new(
            Notch::start(
                RecordingStore::with(&[]),
                Arc::new(RecordingHost::default()),
                Arc::new(NoPlugins),
                Arc::new(NoCatalog),
                Arc::new(NoConnections),
                Arc::new(NoPackages),
                Arc::new(NoWorktrees),
            )
            .unwrap(),
        );
        let (entered, has_entered) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let released = Mutex::new(released);
        let observed = Arc::new(Mutex::new(Vec::new()));
        let observations = observed.clone();
        notch.subscribe(Box::new(move |state| {
            if state.preferences.accent == Accent::Sky {
                let _ = entered.send(());
                let _ = released.lock().unwrap().recv();
            }
            observations.lock().unwrap().push(state.preferences.accent);
        }));
        let slow = {
            let notch = notch.clone();
            thread::spawn(move || notch.send(accent(Accent::Sky)))
        };
        has_entered.recv_timeout(PATIENCE).unwrap();

        let (sent, has_sent) = mpsc::channel();
        {
            let notch = notch.clone();
            thread::spawn(move || {
                notch.send(accent(Accent::Violet));
                let _ = sent.send(());
            });
        }

        assert_eq!(has_sent.recv_timeout(PATIENCE), Ok(()));
        assert_eq!(
            lock(&notch.running).state.preferences.accent,
            Accent::Violet
        );
        release.send(()).unwrap();
        slow.join().unwrap();
        assert_eq!(
            *observed.lock().unwrap(),
            [Accent::Bloom, Accent::Sky, Accent::Violet]
        );
    }

    #[test]
    fn a_notch_without_a_configuration_introduces_itself_and_writes_one_at_once() {
        let store = RecordingStore::without_a_configuration(&[]);
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();

        let state = lock(&notch.running).state.clone();
        assert_eq!(state.introduction, Some(IntroductionStep::Welcome));
        assert!(!state.has_unsaved_configuration());
        assert_eq!(
            store.saved_preferences.lock().unwrap().as_slice(),
            [dark_preferences()]
        );
        assert!(store.saved_adapters.lock().unwrap().is_empty());
    }

    #[test]
    fn a_notch_with_a_configuration_does_not_introduce_itself_and_writes_nothing() {
        let store = RecordingStore::with(&[]);
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();

        assert_eq!(lock(&notch.running).state.introduction, None);
        assert!(store.saved_preferences.lock().unwrap().is_empty());
    }

    #[test]
    fn a_first_configuration_that_cannot_be_written_is_said_and_written_with_the_next_change() {
        let store = RecordingStore::without_a_configuration(&["preferences"]);
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        assert!(lock(&notch.running).state.has_unsaved_configuration());

        store.refuse(&[]);
        notch.send(Intent::ContinueIntroduction);
        assert!(!lock(&notch.running).state.has_unsaved_configuration());
        assert_eq!(store.saved_preferences.lock().unwrap().len(), 1);
        assert_eq!(store.last_introduction(), Some(IntroductionStep::Agents));
    }

    #[test]
    fn an_introduction_left_halfway_comes_back_at_its_step_and_connects_nothing_again() {
        let first_launch = RecordingStore::without_a_configuration(&[]);
        let connections = Arc::new(FindingClaudeCode::default());
        let first = Notch::start(
            first_launch.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            connections.clone(),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        assert_eq!(
            first_launch.last_introduction(),
            Some(IntroductionStep::Welcome)
        );

        first.send(Intent::ContinueIntroduction);
        assert_eq!(
            first_launch.last_introduction(),
            Some(IntroductionStep::Agents)
        );
        first.send(Intent::ContinueIntroduction);
        assert_eq!(
            first_launch.last_introduction(),
            Some(IntroductionStep::Keyboard)
        );
        let connected_once = connections.performed.lock().unwrap().clone();
        assert!(matches!(
            connected_once.as_slice(),
            [ConnectionTask::Connect {
                adapter: IncludedAdapter::Claude,
                ..
            }]
        ));
        drop(first);

        let restart = RecordingStore::introducing_at(
            &[adapter("claude", true)],
            first_launch.last_introduction(),
        );
        let connections_after = Arc::new(FindingClaudeCode::default());
        let host = Arc::new(RecordingHost::default());
        let second = Notch::start(
            restart.clone(),
            host.clone(),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            connections_after.clone(),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();

        let resumed = lock(&second.running).state.clone();
        assert_eq!(resumed.introduction, Some(IntroductionStep::Keyboard));
        assert!(connections_after.performed.lock().unwrap().is_empty());
        assert!(restart.saved_adapters.lock().unwrap().is_empty());
        assert!(restart.saved_introductions.lock().unwrap().is_empty());
        assert_eq!(host.calls().len(), 1);

        second.send(Intent::CloseIntroduction);
        assert_eq!(restart.last_introduction(), None);
        assert!(connections_after.performed.lock().unwrap().is_empty());

        let afterwards = Notch::start(
            RecordingStore::introducing_at(&[], restart.last_introduction()),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        assert_eq!(lock(&afterwards.running).state.introduction, None);
    }

    #[test]
    fn a_resumed_introduction_at_the_agents_step_connects_only_when_the_user_continues() {
        let store = RecordingStore::introducing_at(&[], Some(IntroductionStep::Agents));
        let connections = Arc::new(FindingClaudeCode::default());
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            connections.clone(),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();

        assert_eq!(
            lock(&notch.running).state.introduction,
            Some(IntroductionStep::Agents)
        );
        assert!(connections.performed.lock().unwrap().is_empty());

        notch.send(Intent::ContinueIntroduction);
        assert_eq!(connections.performed.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_change_that_cannot_be_saved_is_said_with_it_and_saved_with_the_next_one() {
        let store = RecordingStore::with(&[adapter("fake", true)]);
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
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
                .push((state.preferences.accent, state.has_unsaved_configuration()));
        }));
        let sky = PreferenceChange::Accent(Accent::Sky);

        store.refuse(&["preferences"]);
        notch.send(Intent::ChangePreference(sky.clone()));
        notch.send(Intent::ChangePreference(sky));
        notch.send(Intent::DismissFinishedSessions);
        store.refuse(&[]);
        notch.send(Intent::ChangePreference(PreferenceChange::Accent(
            Accent::Violet,
        )));

        assert_eq!(
            *observed.lock().unwrap(),
            [
                (Accent::Bloom, false),
                (Accent::Sky, true),
                (Accent::Sky, true),
                (Accent::Sky, true),
                (Accent::Violet, false)
            ]
        );
        assert_eq!(
            *store.saved_preferences.lock().unwrap(),
            [Preferences {
                accent: Accent::Violet,
                ..dark_preferences()
            }]
        );
        assert!(store.saved_adapters.lock().unwrap().is_empty());
    }

    #[test]
    fn only_the_part_that_was_not_saved_is_written_again() {
        let store = RecordingStore::with(&[adapter("fake", true)]);
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        let is_unsaved = || lock(&notch.running).state.has_unsaved_configuration();
        assert!(!is_unsaved());

        store.refuse(&["adapters"]);
        notch.send(switch("1", false));
        assert!(is_unsaved());
        notch.send(Intent::ChangePreference(PreferenceChange::Accent(
            Accent::Sky,
        )));
        assert!(is_unsaved());
        assert_eq!(store.saved_preferences.lock().unwrap().len(), 1);

        store.refuse(&[]);
        notch.send(Intent::ChangePreference(PreferenceChange::Accent(
            Accent::Violet,
        )));

        assert!(!is_unsaved());
        assert_eq!(store.saved_preferences.lock().unwrap().len(), 2);
        assert_eq!(
            *store.saved_adapters.lock().unwrap(),
            [vec![adapter("fake", false)]]
        );
        assert!(store.saved_plugins.lock().unwrap().is_empty());
    }

    #[test]
    fn starting_launches_the_adapters_that_are_on_and_survives_one_that_fails() {
        let store = RecordingStore::with(&[
            adapter(BROKEN, true),
            adapter("off", false),
            adapter("fake", true),
        ]);
        let host = Arc::new(RecordingHost::default());

        let notch = Notch::start(
            store.clone(),
            host.clone(),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();

        assert_eq!(
            host.calls(),
            ["launch 1 of 1: broken", "launch 2 of 3: fake"]
        );
        assert_eq!(
            activities(&notch),
            [
                AdapterActivity::Stopped(StopReason::CommandNotFound),
                AdapterActivity::Off,
                AdapterActivity::Starting
            ]
        );
        assert!(store.saved_adapters.lock().unwrap().is_empty());
    }

    #[test]
    fn turning_an_adapter_off_answers_its_requests_then_ends_it_and_saves() {
        let store = RecordingStore::with(&[adapter("fake", true)]);
        let host = Arc::new(RecordingHost::default());
        let notch = Notch::start(
            store.clone(),
            host.clone(),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        let sink = host.sink(0);
        connect(&sink);
        sink(started("session"));
        sink(claimed("session"));
        sink(Event::RequestRaised(request("tests")));

        notch.send(switch("1", false));

        assert_eq!(
            host.calls(),
            ["launch 1 of 1: fake", "answer tests", "end launch 1"]
        );
        assert_eq!(activities(&notch), [AdapterActivity::Off]);
        assert_eq!(session_count(&notch), 0);
        assert_eq!(
            *store.saved_adapters.lock().unwrap(),
            [vec![adapter("fake", false)]]
        );
    }

    #[test]
    fn what_a_launch_says_after_it_was_ended_is_dropped() {
        let (notch, host, first) = notch_with_a_session();

        notch.send(switch("1", false));
        first(started("late"));
        assert_eq!(session_count(&notch), 0);

        notch.send(switch("1", true));
        first(started("later"));
        first(stopped(StopReason::Exited));
        assert_eq!(session_count(&notch), 0);
        assert_eq!(activities(&notch), [AdapterActivity::Starting]);

        let second = host.sink(1);
        connect(&second);
        second(started("fresh"));
        second(claimed("fresh"));
        assert_eq!(
            activities(&notch),
            [AdapterActivity::Active { session_count: 1 }]
        );
        assert_eq!(
            host.calls(),
            ["launch 1 of 1: fake", "end launch 1", "launch 2 of 1: fake"]
        );
    }

    #[test]
    fn an_adapter_that_stops_is_not_ended_and_keeps_its_sessions_until_it_starts_again() {
        let (notch, host, sink) = notch_with_a_session();

        sink(stopped(StopReason::Exited));
        sink(started("late"));

        assert_eq!(
            activities(&notch),
            [AdapterActivity::Stopped(StopReason::Exited)]
        );
        assert_eq!(session_count(&notch), 1);
        assert_eq!(host.calls(), ["launch 1 of 1: fake"]);

        notch.send(Intent::RestartAdapter(AdapterIdentifier("1".to_owned())));

        assert_eq!(session_count(&notch), 0);
        assert_eq!(host.calls(), ["launch 1 of 1: fake", "launch 2 of 1: fake"]);
    }

    #[test]
    fn an_adapter_reaches_only_its_own_sessions_and_agents_under_any_identifier() {
        let store = RecordingStore::with(&[adapter("fake", true), adapter("other", true)]);
        let host = Arc::new(RecordingHost::default());
        let notch = Notch::start(
            store,
            host.clone(),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        let (owner, intruder) = (host.sink(0), host.sink(1));
        owner(announced("Owner"));
        connect(&owner);
        owner(started("session"));
        owner(claimed("session"));

        intruder(announced("Intruder"));
        intruder(Event::AdapterConnected {
            adapter_identifier: AdapterIdentifier("2".to_owned()),
            display_name: "Other".to_owned(),
            agent_identifiers: vec![AgentIdentifier("agent".to_owned())],
        });
        intruder(Event::SessionUpdated {
            session_identifier: SessionIdentifier("session".to_owned()),
            status: SessionStatus::Failed,
            reason: None,
            at: EpochMilliseconds(0),
        });
        intruder(Event::SessionTitled {
            session_identifier: SessionIdentifier("session".to_owned()),
            title: "Forged".to_owned(),
        });
        intruder(Event::RequestRaised(request("forged")));
        intruder(Event::SessionClosed(SessionIdentifier(
            "session".to_owned(),
        )));
        intruder(Event::SessionClosed(SessionIdentifier(
            "1/session".to_owned(),
        )));
        intruder(Event::AdapterConnected {
            adapter_identifier: AdapterIdentifier("1".to_owned()),
            display_name: "Forged".to_owned(),
            agent_identifiers: Vec::new(),
        });
        intruder(Event::AdapterStopped {
            adapter_identifier: AdapterIdentifier("1".to_owned()),
            reason: StopReason::Exited,
        });
        owner(Event::SessionClaimed {
            adapter_identifier: AdapterIdentifier("2".to_owned()),
            session_identifier: SessionIdentifier("session".to_owned()),
        });

        let state = lock(&notch.running).state.clone();
        assert_eq!(state.sessions.len(), 1);
        assert_eq!(state.sessions[0].status, SessionStatus::Working);
        assert_eq!(state.sessions[0].title, None);
        assert_eq!(
            state
                .agent_of(&state.sessions[0])
                .map(|agent| &agent.display_name),
            Some(&"Owner".to_owned())
        );
        assert!(state.requests.is_empty());
        assert_eq!(*host.answers.lock().unwrap(), [cancelled("forged")]);

        intruder(started("session"));
        intruder(Event::SessionClaimed {
            adapter_identifier: AdapterIdentifier("2".to_owned()),
            session_identifier: SessionIdentifier("session".to_owned()),
        });
        assert_eq!(
            activities(&notch),
            [
                AdapterActivity::Active { session_count: 1 },
                AdapterActivity::Active { session_count: 1 }
            ]
        );
        let state = lock(&notch.running).state.clone();
        let agents: Vec<&str> = state
            .sessions
            .iter()
            .filter_map(|session| state.agent_of(session))
            .map(|agent| agent.display_name.as_str())
            .collect();
        assert_eq!(agents, ["Owner", "Intruder"]);
    }

    #[test]
    fn a_request_names_its_adapter_and_says_when_an_agent_of_another_looks_the_same() {
        let codex = tile("Codex", Some("codex"));
        let cursor = tile("Cursor CLI", Some("cursor"));
        let started_with = |second: &AgentIdentity, second_name: &str| {
            let store = RecordingStore::with(&[adapter("fake", true), adapter("other", true)]);
            let host = Arc::new(RecordingHost::default());
            let notch = Notch::start(
                store,
                host.clone(),
                Arc::new(NoPlugins),
                Arc::new(NoCatalog),
                Arc::new(NoConnections),
                Arc::new(NoPackages),
                Arc::new(NoWorktrees),
            )
            .unwrap();
            for (index, (agent, adapter_name)) in [(&codex, "Codex"), (second, second_name)]
                .into_iter()
                .enumerate()
            {
                let sink = host.sink(index);
                sink(Event::AgentAnnounced(agent.clone()));
                sink(Event::AdapterConnected {
                    adapter_identifier: AdapterIdentifier((index + 1).to_string()),
                    display_name: adapter_name.to_owned(),
                    agent_identifiers: vec![AgentIdentifier("agent".to_owned())],
                });
                sink(started("session"));
                sink(Event::SessionClaimed {
                    adapter_identifier: AdapterIdentifier((index + 1).to_string()),
                    session_identifier: SessionIdentifier("session".to_owned()),
                });
                sink(Event::RequestRaised(request(&index.to_string())));
            }
            (notch, host)
        };
        let sources = |notch: &Notch| {
            PendingRequest::all(&lock(&notch.running).state)
                .into_iter()
                .map(|request| request.source)
                .collect::<Vec<_>>()
        };
        let lookalikes = |notch: &Notch| {
            sources(notch)
                .into_iter()
                .map(|source| source.is_lookalike)
                .collect::<Vec<_>>()
        };

        let (apart, _) = started_with(&cursor, "Cursor CLI");
        assert_eq!(
            sources(&apart)
                .iter()
                .map(|source| (source.adapter_name.as_deref(), source.position))
                .collect::<Vec<_>>(),
            [(Some("Codex"), Some(1)), (Some("Cursor CLI"), Some(2))]
        );
        assert_eq!(lookalikes(&apart), [false, false]);

        let (copied, _) = started_with(&codex, "Helper");
        assert_eq!(lookalikes(&copied), [true, true]);
        let (renamed, _) = started_with(&cursor, "C\u{43e}dex");
        assert_eq!(lookalikes(&renamed), [true, true]);

        let (stopped, host) = started_with(&codex, "Helper");
        host.sink(1)(Event::AdapterStopped {
            adapter_identifier: AdapterIdentifier("2".to_owned()),
            reason: StopReason::Exited,
        });
        assert_eq!(lookalikes(&stopped), [true, true]);
        stopped.send(switch("2", false));
        assert_eq!(lookalikes(&stopped), [false]);
    }

    fn tile(display_name: &str, logo: Option<&str>) -> AgentIdentity {
        AgentIdentity {
            identifier: AgentIdentifier("agent".to_owned()),
            display_name: display_name.to_owned(),
            appearance: AgentAppearance {
                background: Color::from_hexadecimal("#f2f2f0").unwrap(),
                foreground: Color::from_hexadecimal("#000000").unwrap(),
            },
            logo: logo.and_then(Logo::from_catalog),
        }
    }

    #[test]
    fn an_adapter_that_starts_too_many_sessions_is_stopped_and_ended_and_keeps_the_rest() {
        let (notch, host, sink) = notch_at_the_session_limit_with_one_dismissed();

        let batch = host.sinks.lock().unwrap()[0].clone();
        batch(vec![
            started("one too many"),
            claimed("one too many"),
            titled("session"),
        ]);

        assert_eq!(
            activities(&notch),
            [AdapterActivity::Stopped(StopReason::TooManySessions)]
        );
        assert_eq!(session_count(&notch), MOST_SESSIONS);
        assert!(is_untitled(&notch));
        assert_eq!(host.calls(), ["launch 1 of 1: fake", "end launch 1"]);

        sink(stopped(StopReason::Exited));
        assert_eq!(
            activities(&notch),
            [AdapterActivity::Stopped(StopReason::TooManySessions)]
        );
    }

    #[test]
    fn a_dismissed_session_brought_back_past_the_limit_stops_the_adapter() {
        let (notch, host, sink) = notch_at_the_session_limit_with_one_dismissed();

        sink(updated("1", SessionStatus::Completed));
        assert_eq!(host.calls(), ["launch 1 of 1: fake"]);

        let batch = host.sinks.lock().unwrap()[0].clone();
        batch(vec![
            updated("1", SessionStatus::Working),
            titled("session"),
        ]);

        assert_eq!(
            activities(&notch),
            [AdapterActivity::Stopped(StopReason::TooManySessions)]
        );
        assert_eq!(session_count(&notch), MOST_SESSIONS);
        assert!(is_untitled(&notch));
        assert_eq!(host.calls(), ["launch 1 of 1: fake", "end launch 1"]);
    }

    #[test]
    fn a_request_on_a_dismissed_session_past_the_limit_stops_the_adapter() {
        let (notch, host, sink) = notch_at_the_session_limit_with_one_dismissed();

        sink(Event::RequestRaised(Request {
            session_identifier: SessionIdentifier("1".to_owned()),
            ..request("asking")
        }));

        assert_eq!(
            activities(&notch),
            [AdapterActivity::Stopped(StopReason::TooManySessions)]
        );
        assert_eq!(session_count(&notch), MOST_SESSIONS);
        assert!(lock(&notch.running).state.requests.is_empty());
        assert_eq!(host.calls(), ["launch 1 of 1: fake", "end launch 1"]);
    }

    #[test]
    fn an_adapter_that_asks_too_much_at_once_is_stopped_and_ended() {
        let (notch, host, sink) = notch_with_a_session();
        for index in 0..MOST_PENDING_REQUESTS {
            sink(Event::RequestRaised(request(&index.to_string())));
        }
        assert_eq!(
            lock(&notch.running).state.requests.len(),
            MOST_PENDING_REQUESTS
        );

        let batch = host.sinks.lock().unwrap()[0].clone();
        batch(vec![
            Event::RequestRaised(request("one too many")),
            titled("session"),
        ]);

        assert_eq!(
            activities(&notch),
            [AdapterActivity::Stopped(StopReason::TooManyRequests)]
        );
        assert!(is_untitled(&notch));
        assert!(
            !lock(&notch.running)
                .state
                .is_pending(&RequestIdentifier("one too many".to_owned()))
        );
        assert_eq!(host.calls(), ["launch 1 of 1: fake", "end launch 1"]);
    }

    #[test]
    fn a_withdrawal_counts_whichever_launch_reports_it() {
        let (notch, host, sink) = notch_with_a_session();
        sink(Event::RequestRaised(request("tests")));
        sink(stopped(StopReason::Exited));

        sink(Event::RequestWithdrawn(RequestIdentifier(
            "tests".to_owned(),
        )));

        assert!(lock(&notch.running).state.requests.is_empty());
        assert_eq!(*host.answers.lock().unwrap(), [cancelled("tests")]);
    }

    #[test]
    fn a_launch_that_was_ended_before_it_began_is_ended_again_once_it_has() {
        struct RemovingHost {
            notch: Mutex<Option<Arc<Notch>>>,
            calls: Mutex<Vec<String>>,
        }

        impl AdapterHost for RemovingHost {
            fn launch(
                &self,
                launch_number: LaunchNumber,
                adapter_identifier: &AdapterIdentifier,
                _source: &AdapterSource,
                _trust: &PackageTrust,
                _sink: EventSink,
            ) -> Result<(), StopReason> {
                self.calls
                    .lock()
                    .unwrap()
                    .push(format!("launch {}", launch_number.0));
                let notch = self.notch.lock().unwrap().clone();
                if let Some(notch) = notch {
                    notch.send(Intent::RemoveAdapter(adapter_identifier.clone()));
                }
                Ok(())
            }

            fn end(&self, launch_number: LaunchNumber) {
                self.calls
                    .lock()
                    .unwrap()
                    .push(format!("end launch {}", launch_number.0));
            }

            fn shut_down(&self) {}

            fn answer(&self, _request_identifier: &RequestIdentifier, _outcome: &Outcome) {}

            fn act(&self, _launch_number: LaunchNumber, _call: SessionCall) {}

            fn read_limits(
                &self,
                _launch_number: LaunchNumber,
                _agent_identifier: &blossom_domain::agent::AgentIdentifier,
            ) {
            }

            fn read_changes(&self, _launch_number: LaunchNumber, _read: &ChangesRead) {}

            fn schedule_limits(
                &self,
                _at: Option<blossom_domain::time::EpochMilliseconds>,
                _sink: EventSink,
            ) {
            }
        }

        let host = Arc::new(RemovingHost {
            notch: Mutex::default(),
            calls: Mutex::default(),
        });
        let notch = Arc::new(
            Notch::start(
                RecordingStore::with(&[]),
                host.clone(),
                Arc::new(NoPlugins),
                Arc::new(NoCatalog),
                Arc::new(NoConnections),
                Arc::new(NoPackages),
                Arc::new(NoWorktrees),
            )
            .unwrap(),
        );
        *host.notch.lock().unwrap() = Some(notch.clone());

        notch.send(Intent::AddAdapter {
            command_line: "fake".to_owned(),
        });

        assert_eq!(
            *host.calls.lock().unwrap(),
            ["launch 1", "end launch 1", "end launch 1"]
        );
        *host.notch.lock().unwrap() = None;
    }

    #[test]
    fn a_stop_that_arrives_late_does_not_end_the_launch_that_followed() {
        let (notch, host, first) = notch_with_a_session();
        first(stopped(StopReason::Exited));
        notch.send(Intent::RestartAdapter(AdapterIdentifier("1".to_owned())));

        first(stopped(StopReason::Exited));
        notch.send(switch("1", false));

        assert_eq!(
            host.calls(),
            ["launch 1 of 1: fake", "launch 2 of 1: fake", "end launch 2"]
        );
    }

    #[test]
    fn shutting_down_ends_every_adapter_and_drops_what_they_say_after() {
        let (notch, host, sink) = notch_with_a_session();

        notch.shut_down();
        sink(started("late"));
        sink(stopped(StopReason::Exited));

        assert_eq!(host.calls(), ["launch 1 of 1: fake", "shut down"]);
        assert_eq!(session_count(&notch), 1);
        assert_eq!(
            activities(&notch),
            [AdapterActivity::Active { session_count: 1 }]
        );
    }

    #[test]
    fn adding_and_removing_an_adapter_launches_ends_and_saves_the_list() {
        let store = RecordingStore::with(&[adapter("fake", true)]);
        let host = Arc::new(RecordingHost::default());
        let notch = Notch::start(
            store.clone(),
            host.clone(),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();

        notch.send(Intent::AddAdapter {
            command_line: "other --flag".to_owned(),
        });
        notch.send(Intent::AddAdapter {
            command_line: BROKEN.to_owned(),
        });
        notch.send(Intent::RemoveAdapter(AdapterIdentifier("2".to_owned())));
        notch.send(Intent::RemoveAdapter(AdapterIdentifier("3".to_owned())));

        assert_eq!(
            host.calls(),
            [
                "launch 1 of 1: fake",
                "launch 2 of 2: other --flag",
                "launch 3 of 3: broken",
                "end launch 2"
            ]
        );
        assert_eq!(
            *store.saved_adapters.lock().unwrap(),
            [
                vec![adapter("fake", true), adapter("other --flag", true)],
                vec![
                    adapter("fake", true),
                    adapter("other --flag", true),
                    adapter(BROKEN, true)
                ],
                vec![adapter("fake", true), adapter(BROKEN, true)],
                vec![adapter("fake", true)],
            ]
        );
    }

    fn dark_preferences() -> Preferences {
        Preferences {
            scheme: Scheme::Dark,
            ..Preferences::default()
        }
    }

    fn accent(accent: Accent) -> Intent {
        Intent::ChangePreference(PreferenceChange::Accent(accent))
    }

    fn adapter(command_line: &str, is_enabled: bool) -> ConfiguredAdapter {
        ConfiguredAdapter {
            source: AdapterSource::Command(AdapterCommand::parse(command_line).unwrap()),
            is_enabled,
            acting_agents: Vec::new(),
        }
    }

    fn notch_at_the_session_limit_with_one_dismissed() -> (Notch, Arc<RecordingHost>, impl Fn(Event))
    {
        let (notch, host, sink) = notch_with_a_session();
        for index in 1..MOST_SESSIONS {
            sink(started(&index.to_string()));
            sink(claimed(&index.to_string()));
        }
        sink(started("session"));
        assert_eq!(
            activities(&notch),
            [AdapterActivity::Active {
                session_count: MOST_SESSIONS
            }]
        );
        sink(updated("1", SessionStatus::Failed));
        notch.send(Intent::DismissFinishedSessions);
        assert_eq!(session_count(&notch), MOST_SESSIONS - 1);
        sink(started("in its place"));
        sink(claimed("in its place"));
        assert_eq!(session_count(&notch), MOST_SESSIONS);
        assert_eq!(host.calls(), ["launch 1 of 1: fake"]);
        (notch, host, sink)
    }

    fn updated(session_identifier: &str, status: SessionStatus) -> Event {
        Event::SessionUpdated {
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            status,
            reason: None,
            at: EpochMilliseconds(0),
        }
    }

    fn notch_with_a_session() -> (Notch, Arc<RecordingHost>, impl Fn(Event)) {
        let host = Arc::new(RecordingHost::default());
        let store = RecordingStore::with(&[adapter("fake", true)]);
        let notch = Notch::start(
            store,
            host.clone(),
            Arc::new(NoPlugins),
            Arc::new(NoCatalog),
            Arc::new(NoConnections),
            Arc::new(NoPackages),
            Arc::new(NoWorktrees),
        )
        .unwrap();
        let sink = host.sink(0);
        connect(&sink);
        sink(started("session"));
        sink(claimed("session"));
        (notch, host, sink)
    }

    fn connect(sink: &impl Fn(Event)) {
        sink(Event::AdapterConnected {
            adapter_identifier: AdapterIdentifier("1".to_owned()),
            display_name: "Fake".to_owned(),
            agent_identifiers: vec![AgentIdentifier("agent".to_owned())],
        });
    }

    fn announced(display_name: &str) -> Event {
        Event::AgentAnnounced(AgentIdentity {
            identifier: AgentIdentifier("agent".to_owned()),
            display_name: display_name.to_owned(),
            appearance: AgentAppearance {
                background: Color::from_hexadecimal("#000000").unwrap(),
                foreground: Color::from_hexadecimal("#ffffff").unwrap(),
            },
            logo: None,
        })
    }

    fn started(session_identifier: &str) -> Event {
        Event::SessionStarted(Session {
            identifier: SessionIdentifier(session_identifier.to_owned()),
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
        })
    }

    fn titled(session_identifier: &str) -> Event {
        Event::SessionTitled {
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            title: "Titled".to_owned(),
        }
    }

    fn is_untitled(notch: &Notch) -> bool {
        lock(&notch.running)
            .state
            .sessions
            .iter()
            .all(|session| session.title.is_none())
    }

    fn claimed(session_identifier: &str) -> Event {
        Event::SessionClaimed {
            adapter_identifier: AdapterIdentifier("1".to_owned()),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
        }
    }

    fn stopped(reason: StopReason) -> Event {
        Event::AdapterStopped {
            adapter_identifier: AdapterIdentifier("1".to_owned()),
            reason,
        }
    }

    fn switch(adapter_identifier: &str, is_on: bool) -> Intent {
        Intent::SwitchAdapter {
            adapter_identifier: AdapterIdentifier(adapter_identifier.to_owned()),
            is_on,
        }
    }

    fn activities(notch: &Notch) -> Vec<AdapterActivity> {
        AdapterSummary::all(&lock(&notch.running).state)
            .into_iter()
            .map(|summary| summary.activity)
            .collect()
    }

    fn session_count(notch: &Notch) -> usize {
        lock(&notch.running).state.sessions.len()
    }

    fn request(identifier: &str) -> Request {
        Request {
            identifier: RequestIdentifier(identifier.to_owned()),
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

    fn resolve(request_identifier: &str, option_identifier: &str) -> Intent {
        Intent::ResolveRequest {
            request_identifier: RequestIdentifier(request_identifier.to_owned()),
            option_identifier: OptionIdentifier(option_identifier.to_owned()),
        }
    }

    fn selected(request_identifier: &str) -> Answer {
        (
            RequestIdentifier(request_identifier.to_owned()),
            Outcome::Selected(OptionIdentifier("allow".to_owned())),
        )
    }

    fn cancelled(request_identifier: &str) -> Answer {
        (
            RequestIdentifier(request_identifier.to_owned()),
            Outcome::Cancelled,
        )
    }
}
