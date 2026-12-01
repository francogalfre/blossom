use std::path::PathBuf;
use std::sync::Arc;

use blossom_application::notch::Notch;
use blossom_infrastructure::adapter::StdioAdapterHost;
use blossom_infrastructure::catalog::{HttpsCatalog, KEYS};
use blossom_infrastructure::plugin::ExtismPluginHost;
use blossom_infrastructure::storage::FileConfigurationStore;

use crate::error::CoreError;
use crate::intent::Intent;
use crate::observer::StateObserver;
use crate::signal::Signal;
use crate::snapshot::Snapshot;

const PLUGIN_FOLDER: &str = "plugins";
const CATALOG_ADDRESS: Option<&str> = None;
const CATALOG_VARIABLE: &str = "BLOSSOM_CATALOG";

#[derive(uniffi::Object)]
pub struct Core {
    notch: Notch,
}

#[uniffi::export]
impl Core {
    #[uniffi::constructor]
    pub fn start(configuration_path: String) -> Result<Arc<Self>, CoreError> {
        let configuration_store = FileConfigurationStore::new(PathBuf::from(configuration_path));
        let adapter_host = StdioAdapterHost::new(configuration_store.folder());
        let plugin_host = ExtismPluginHost::new(
            configuration_store.folder().join(PLUGIN_FOLDER),
            std::env::home_dir(),
        );
        let catalog_address = std::env::var(CATALOG_VARIABLE)
            .ok()
            .or_else(|| CATALOG_ADDRESS.map(str::to_owned));
        let catalog_source = HttpsCatalog::new(catalog_address.as_deref(), &KEYS);
        let notch = Notch::start(
            Arc::new(configuration_store),
            Arc::new(adapter_host),
            Arc::new(plugin_host),
            Arc::new(catalog_source),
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

    pub fn shut_down(&self) {
        self.notch.shut_down();
    }
}
