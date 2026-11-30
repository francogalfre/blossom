use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use thiserror::Error;

use crate::event::Event;
use crate::intent::Intent;
use crate::ports::{AdapterError, AdapterHost, ConfigurationStore, StorageError};
use crate::reducer::reduce;
use crate::state::NotchState;

pub type Observer = Box<dyn Fn(&NotchState) + Send + Sync>;

pub struct Notch {
    shared: Arc<Mutex<Shared>>,
    adapter_host: Arc<dyn AdapterHost>,
}

#[derive(Default)]
struct Shared {
    state: NotchState,
    observers: Vec<Observer>,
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
        configuration_store: &dyn ConfigurationStore,
        adapter_host: Arc<dyn AdapterHost>,
    ) -> Result<Self, StartError> {
        let configuration = configuration_store.load()?;
        let notch = Self {
            shared: Arc::default(),
            adapter_host,
        };

        for command in &configuration.adapters {
            let shared = Arc::clone(&notch.shared);
            notch
                .adapter_host
                .launch(command, Arc::new(move |event| lock(&shared).apply(event)))?;
        }
        Ok(notch)
    }

    pub fn subscribe(&self, observer: Observer) {
        let mut shared = lock(&self.shared);
        observer(&shared.state);
        shared.observers.push(observer);
    }

    pub fn send(&self, intent: Intent) {
        let Intent::ResolveRequest {
            request_identifier,
            option_identifier,
        } = intent.clone()
        else {
            lock(&self.shared).apply(Event::IntentReceived(intent));
            return;
        };

        let was_resolved = {
            let mut shared = lock(&self.shared);
            let was_pending = shared.state.is_pending(&request_identifier);
            shared.apply(Event::IntentReceived(intent));
            was_pending && !shared.state.is_pending(&request_identifier)
        };
        if was_resolved {
            self.adapter_host
                .answer(&request_identifier, &option_identifier);
        }
    }
}

impl Shared {
    fn apply(&mut self, event: Event) {
        self.state = reduce(std::mem::take(&mut self.state), event);
        for observer in &self.observers {
            observer(&self.state);
        }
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
        Request, RequestIdentifier, RequestKind,
    };
    use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

    use super::*;
    use crate::configuration::{AdapterCommand, Configuration};
    use crate::ports::EventSink;

    type Answer = (RequestIdentifier, PermissionOptionIdentifier);

    struct SingleAdapterStore;

    impl ConfigurationStore for SingleAdapterStore {
        fn load(&self) -> Result<Configuration, StorageError> {
            Ok(Configuration {
                adapters: vec![AdapterCommand {
                    program: "fake".to_owned(),
                    arguments: Vec::new(),
                    working_directory: PathBuf::new(),
                }],
            })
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

        fn answer(
            &self,
            request_identifier: &RequestIdentifier,
            option_identifier: &PermissionOptionIdentifier,
        ) {
            self.answers
                .lock()
                .unwrap()
                .push((request_identifier.clone(), option_identifier.clone()));
        }
    }

    #[test]
    fn resolving_a_request_answers_the_adapter_host() {
        let host = Arc::new(RecordingHost::default());
        let notch = Notch::start(&SingleAdapterStore, host.clone()).unwrap();
        let sink = host.sink.lock().unwrap().clone().unwrap();
        sink(Event::SessionStarted(Session {
            identifier: SessionIdentifier("session".to_owned()),
            agent_identifier: AgentIdentifier("agent".to_owned()),
            status: SessionStatus::Working,
        }));
        sink(Event::RequestRaised(request("tests")));
        sink(Event::RequestRaised(request("deploy")));

        notch.send(resolve("tests", "postpone"));
        notch.send(resolve("unknown", "allow"));
        assert!(host.answers.lock().unwrap().is_empty());

        notch.send(resolve("tests", "allow"));
        assert_eq!(*host.answers.lock().unwrap(), [answer("tests")]);

        notch.send(resolve("deploy", "allow"));
        assert_eq!(
            *host.answers.lock().unwrap(),
            [answer("tests"), answer("deploy")]
        );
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

    fn answer(request_identifier: &str) -> Answer {
        (
            RequestIdentifier(request_identifier.to_owned()),
            PermissionOptionIdentifier("allow".to_owned()),
        )
    }
}
