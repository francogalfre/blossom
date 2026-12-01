use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blossom_domain::request::RequestIdentifier;
use thiserror::Error;

use crate::event::Event;
use crate::intent::Intent;
use crate::outcome::{Outcome, outcomes};
use crate::ports::{AdapterError, AdapterHost, ConfigurationStore, StorageError};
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
    ) -> Result<Self, StartError> {
        let configuration = configuration_store.load()?;
        let notch = Self {
            shared: Arc::new(Mutex::new(Shared {
                state: NotchState {
                    preferences: configuration.preferences,
                    ..NotchState::default()
                },
                observers: Vec::new(),
                configuration_store,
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
    fn apply(&mut self, event: Event) -> Vec<(RequestIdentifier, Outcome)> {
        let previously_pending = self.state.requests.clone();
        let previous_preferences = self.state.preferences.clone();
        self.state = reduce(std::mem::take(&mut self.state), event.clone());
        if self.state.preferences != previous_preferences {
            self.configuration_store.save(&self.state.preferences);
        }
        for observer in &self.observers {
            observer(&self.state);
        }
        outcomes(&previously_pending, &event, &self.state)
    }
}

fn handle(shared: &Mutex<Shared>, adapter_host: &dyn AdapterHost, event: Event) {
    let outcomes = lock(shared).apply(event);
    for (request_identifier, outcome) in outcomes {
        adapter_host.answer(&request_identifier, &outcome);
    }
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use blossom_domain::agent::AgentIdentifier;
    use blossom_domain::request::{
        PermissionOption, PermissionOptionIdentifier, PermissionOptionKind, PermissionRequest,
        Request, RequestKind,
    };
    use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};
    use blossom_domain::time::EpochMilliseconds;

    use super::*;
    use crate::configuration::{AdapterCommand, Configuration};
    use crate::ports::EventSink;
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
            })
        }

        fn save(&self, preferences: &Preferences) {
            self.saved.lock().unwrap().push(preferences.clone());
        }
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
    fn a_changed_preference_is_saved_and_observed() {
        let store = Arc::new(SingleAdapterStore::default());
        let notch = Notch::start(store.clone(), Arc::new(RecordingHost::default())).unwrap();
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
        let notch = Notch::start(Arc::new(SingleAdapterStore::default()), host.clone()).unwrap();
        let sink = host.sink.lock().unwrap().clone().unwrap();
        sink(Event::SessionStarted(Session {
            identifier: SessionIdentifier("session".to_owned()),
            agent_identifier: AgentIdentifier("agent".to_owned()),
            status: SessionStatus::Working,
            title: None,
            reason: None,
            since: EpochMilliseconds(0),
            activity: None,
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
