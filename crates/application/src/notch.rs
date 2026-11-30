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
        adapter_host: &dyn AdapterHost,
    ) -> Result<Self, StartError> {
        let configuration = configuration_store.load()?;
        let notch = Self {
            shared: Arc::default(),
        };

        for command in &configuration.adapters {
            let shared = Arc::clone(&notch.shared);
            adapter_host.launch(command, Arc::new(move |event| dispatch(&shared, event)))?;
        }
        Ok(notch)
    }

    pub fn subscribe(&self, observer: Observer) {
        let mut shared = lock(&self.shared);
        observer(&shared.state);
        shared.observers.push(observer);
    }

    pub fn send(&self, intent: Intent) {
        dispatch(&self.shared, Event::IntentReceived(intent));
    }
}

fn dispatch(shared: &Mutex<Shared>, event: Event) {
    let mut shared = lock(shared);
    shared.state = reduce(std::mem::take(&mut shared.state), event);
    for observer in &shared.observers {
        observer(&shared.state);
    }
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}
