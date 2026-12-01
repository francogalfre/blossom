use std::path::{Path, PathBuf};
use std::sync::Arc;

use blossom_application::notch::Notch;
use blossom_infrastructure::adapter::StdioAdapterHost;
use blossom_infrastructure::plugin::ExtismPluginHost;
use blossom_infrastructure::storage::FileConfigurationStore;

use crate::error::CoreError;
use crate::intent::Intent;
use crate::observer::StateObserver;
use crate::signal::Signal;
use crate::snapshot::Snapshot;

const PLUGIN_FOLDER: &str = "plugins";

#[derive(uniffi::Object)]
pub struct Core {
    notch: Notch,
}

#[uniffi::export]
impl Core {
    #[uniffi::constructor]
    pub fn start(configuration_path: String) -> Result<Arc<Self>, CoreError> {
        let configuration_file = PathBuf::from(configuration_path);
        let plugin_folder = configuration_file
            .parent()
            .unwrap_or(Path::new("."))
            .join(PLUGIN_FOLDER);
        let notch = Notch::start(
            Arc::new(FileConfigurationStore::new(configuration_file)),
            Arc::new(StdioAdapterHost::default()),
            Arc::new(ExtismPluginHost::new(plugin_folder, std::env::home_dir())),
        )?;
        Ok(Arc::new(Self { notch }))
    }

    pub fn subscribe(&self, observer: Arc<dyn StateObserver>) {
        self.notch.subscribe(Box::new(move |notch_state| {
            observer.state_changed(Snapshot::from(notch_state));
        }));
    }

    pub fn send(&self, intent: Intent) {
        self.notch.send(intent.into());
    }

    pub fn report(&self, signal: Signal) {
        self.notch.report(signal.into());
    }
}
