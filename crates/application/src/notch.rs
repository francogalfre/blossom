use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use blossom_domain::request::RequestIdentifier;
use thiserror::Error;

use crate::event::Event;
use crate::intent::Intent;
use crate::outcome::{Outcome, outcomes};
use crate::plugin::{PluginRegistry, PluginTask, tasks};
use crate::ports::{
    AdapterError, AdapterHost, ConfigurationStore, EventSink, PluginHost, StorageError,
};
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::NotchState;

pub type Observer = Box<dyn Fn(&NotchState) + Send + Sync>;

pub struct Notch {
    shared: Arc<Mutex<Shared>>,
    adapter_host: Arc<dyn AdapterHost>,
}

struct Shared {
    state: NotchState,
    observers: Vec<Observer>,
    configuration_store: Arc<dyn ConfigurationStore>,
    plugin_host: Arc<dyn PluginHost>,
}

struct Effects {
    outcomes: Vec<(RequestIdentifier, Outcome)>,
    tasks: Vec<PluginTask>,
    plugin_host: Arc<dyn PluginHost>,
}

#[derive(Debug, Error)]
pub enum StartError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Adapter(#[from] AdapterError),
}

impl Notch {
    pub fn start(
        configuration_store: Arc<dyn ConfigurationStore>,
        adapter_host: Arc<dyn AdapterHost>,
        plugin_host: Arc<dyn PluginHost>,
    ) -> Result<Self, StartError> {
        let configuration = configuration_store.load()?;
        let notch = Self {
            shared: Arc::new(Mutex::new(Shared {
                state: NotchState {
                    preferences: configuration.preferences,
                    plugins: PluginRegistry {
                        settings: configuration.plugins,
                        ..PluginRegistry::default()
                    },
                    ..NotchState::default()
                },
                observers: Vec::new(),
                configuration_store,
                plugin_host: Arc::clone(&plugin_host),
            })),
            adapter_host,
        };

        for command in &configuration.adapters {
            let shared = Arc::clone(&notch.shared);
            let adapter_host = Arc::clone(&notch.adapter_host);
            notch.adapter_host.launch(
                command,
                Arc::new(move |event| handle(&shared, adapter_host.as_ref(), event)),
            )?;
        }
        plugin_host.start(weak_sink(&notch.shared, &notch.adapter_host));
        Ok(notch)
    }

    pub fn subscribe(&self, observer: Observer) {
        let mut shared = lock(&self.shared);
        observer(&shared.state);
        shared.observers.push(observer);
    }

    pub fn send(&self, intent: Intent) {
        handle(
            &self.shared,
            self.adapter_host.as_ref(),
            Event::IntentReceived(intent),
        );
    }

    pub fn report(&self, signal: Signal) {
        handle(
            &self.shared,
            self.adapter_host.as_ref(),
            Event::SignalReceived(signal),
        );
    }
}

impl Shared {
    fn apply(&mut self, event: Event) -> Effects {
        let previously_pending = self.state.requests.clone();
        let previous_preferences = self.state.preferences.clone();
        let previous_plugins = self.state.plugins.clone();
        self.state = reduce(std::mem::take(&mut self.state), event.clone());
        if self.state.preferences != previous_preferences {
            self.configuration_store.save(&self.state.preferences);
        }
        if self.state.plugins.settings != previous_plugins.settings {
            self.configuration_store
                .save_plugins(&self.state.plugins.settings);
        }
        for observer in &self.observers {
            observer(&self.state);
        }
        Effects {
            outcomes: outcomes(&previously_pending, &event, &self.state),
            tasks: tasks(&previous_plugins, &event, &self.state.plugins),
            plugin_host: Arc::clone(&self.plugin_host),
        }
    }
}

fn handle(shared: &Mutex<Shared>, adapter_host: &dyn AdapterHost, event: Event) {
    let effects = lock(shared).apply(event);
    for (request_identifier, outcome) in effects.outcomes {
        adapter_host.answer(&request_identifier, &outcome);
    }
    for task in effects.tasks {
        effects.plugin_host.perform(task);
    }
}

fn weak_sink(shared: &Arc<Mutex<Shared>>, adapter_host: &Arc<dyn AdapterHost>) -> EventSink {
    let shared: Weak<Mutex<Shared>> = Arc::downgrade(shared);
    let adapter_host = Arc::clone(adapter_host);
    Arc::new(move |event| {
        if let Some(shared) = shared.upgrade() {
            handle(&shared, adapter_host.as_ref(), event);
        }
    })
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use blossom_domain::agent::AgentIdentifier;
    use blossom_domain::request::{
        PermissionOption, PermissionOptionIdentifier, PermissionOptionKind, PermissionRequest,
        Request, RequestKind,
    };
    use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

    use super::*;
    use crate::configuration::{AdapterCommand, Configuration};
    use crate::plugin::{PluginIdentifier, PluginSettings};
    use crate::preferences::{Accent, PreferenceChange, Preferences, Scheme};

    type Answer = (RequestIdentifier, Outcome);

    #[derive(Default)]
    struct SingleAdapterStore {
        saved: Mutex<Vec<Preferences>>,
    }

    impl ConfigurationStore for SingleAdapterStore {
        fn load(&self) -> Result<Configuration, StorageError> {
            Ok(Configuration {
                adapters: vec![AdapterCommand {
                    program: "fake".to_owned(),
                    arguments: Vec::new(),
                    working_directory: PathBuf::new(),
                }],
                preferences: dark_preferences(),
                plugins: BTreeMap::new(),
            })
        }

        fn save(&self, preferences: &Preferences) {
            self.saved.lock().unwrap().push(preferences.clone());
        }

        fn save_plugins(&self, _settings: &BTreeMap<PluginIdentifier, PluginSettings>) {}
    }

    struct NoPlugins;

    impl PluginHost for NoPlugins {
        fn start(&self, _sink: EventSink) {}

        fn perform(&self, _task: PluginTask) {}
    }

    #[derive(Default)]
    struct RecordingHost {
        sink: Mutex<Option<EventSink>>,
        answers: Mutex<Vec<Answer>>,
    }

    impl AdapterHost for RecordingHost {
        fn launch(&self, _command: &AdapterCommand, sink: EventSink) -> Result<(), AdapterError> {
            *self.sink.lock().unwrap() = Some(sink);
            Ok(())
        }

        fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome) {
            self.answers
                .lock()
                .unwrap()
                .push((request_identifier.clone(), outcome.clone()));
        }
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
    fn a_request_without_a_session_is_cancelled() {
        let (notch, host, sink) = notch_with_a_session();
        sink(Event::RequestRaised(request("tests")));
        sink(Event::SessionUpdated {
            session_identifier: SessionIdentifier("session".to_owned()),
            status: SessionStatus::Failed,
        });
        assert!(host.answers.lock().unwrap().is_empty());

        notch.send(Intent::DismissFinishedSessions);
        assert_eq!(*host.answers.lock().unwrap(), [cancelled("tests")]);

        sink(Event::RequestRaised(request("deploy")));
        assert_eq!(
            *host.answers.lock().unwrap(),
            [cancelled("tests"), cancelled("deploy")]
        );
    }

    #[test]
    fn a_changed_preference_is_saved_and_observed() {
        let store = Arc::new(SingleAdapterStore::default());
        let notch = Notch::start(
            store.clone(),
            Arc::new(RecordingHost::default()),
            Arc::new(NoPlugins),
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
            store.saved.lock().unwrap().as_slice(),
            std::slice::from_ref(&dark_and_sky)
        );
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

    fn dark_preferences() -> Preferences {
        Preferences {
            scheme: Scheme::Dark,
            ..Preferences::default()
        }
    }

    fn notch_with_a_session() -> (Notch, Arc<RecordingHost>, EventSink) {
        let host = Arc::new(RecordingHost::default());
        let notch = Notch::start(
            Arc::new(SingleAdapterStore::default()),
            host.clone(),
            Arc::new(NoPlugins),
        )
        .unwrap();
        let sink = host.sink.lock().unwrap().clone().unwrap();
        sink(Event::SessionStarted(Session {
            identifier: SessionIdentifier("session".to_owned()),
            agent_identifier: AgentIdentifier("agent".to_owned()),
            status: SessionStatus::Working,
        }));
        (notch, host, sink)
    }

    fn request(identifier: &str) -> Request {
        Request {
            identifier: RequestIdentifier(identifier.to_owned()),
            session_identifier: SessionIdentifier("session".to_owned()),
            kind: RequestKind::Permission(PermissionRequest {
                description: "run the tests".to_owned(),
                options: vec![PermissionOption {
                    identifier: PermissionOptionIdentifier("allow".to_owned()),
                    name: "Allow".to_owned(),
                    kind: PermissionOptionKind::AllowOnce,
                }],
            }),
        }
    }

    fn resolve(request_identifier: &str, option_identifier: &str) -> Intent {
        Intent::ResolveRequest {
            request_identifier: RequestIdentifier(request_identifier.to_owned()),
            option_identifier: PermissionOptionIdentifier(option_identifier.to_owned()),
        }
    }

    fn selected(request_identifier: &str) -> Answer {
        (
            RequestIdentifier(request_identifier.to_owned()),
            Outcome::Selected(PermissionOptionIdentifier("allow".to_owned())),
        )
    }

    fn cancelled(request_identifier: &str) -> Answer {
        (
            RequestIdentifier(request_identifier.to_owned()),
            Outcome::Cancelled,
        )
    }
}
