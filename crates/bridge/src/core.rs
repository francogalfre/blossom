use std::path::PathBuf;
use std::sync::Arc;

use blossom_application::notch::Notch;
use blossom_application::state;
use blossom_infrastructure::adapter::StdioAdapterHost;
use blossom_infrastructure::storage::FileConfigurationStore;

use crate::ear::Ear;
use crate::error::CoreError;
use crate::intent::Intent;
use crate::observer::StateObserver;

#[derive(uniffi::Object)]
pub struct Core {
    notch: Notch,
}

#[uniffi::export]
impl Core {
    #[uniffi::constructor]
    pub fn start(configuration_path: String) -> Result<Arc<Self>, CoreError> {
        let configuration_store = FileConfigurationStore::new(PathBuf::from(configuration_path));
        let notch = Notch::start(&configuration_store, &StdioAdapterHost)?;
        Ok(Arc::new(Self { notch }))
    }

    pub fn subscribe(&self, observer: Arc<dyn StateObserver>) {
        self.notch.subscribe(Box::new(move |notch_state| {
            observer.state_changed(Ear::from(state::Ear::from(notch_state)));
        }));
    }

    pub fn send(&self, intent: Intent) {
        self.notch.send(intent.into());
    }
}
