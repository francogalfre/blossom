use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use blossom_application::plugin::{PluginIdentifier, Secret};
use blossom_application::ports::CredentialStore;

#[derive(Default)]
pub struct CredentialMemory {
    secrets: Mutex<BTreeMap<(PluginIdentifier, String), Secret>>,
}

impl CredentialStore for CredentialMemory {
    fn read(&self, plugin: &PluginIdentifier, host: &str) -> Option<Secret> {
        self.secrets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(plugin.clone(), host.to_owned()))
            .cloned()
    }

    fn write(&self, plugin: &PluginIdentifier, host: &str, secret: &Secret) -> bool {
        self.secrets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((plugin.clone(), host.to_owned()), secret.clone());
        true
    }

    fn delete(&self, plugin: &PluginIdentifier, host: &str) {
        self.secrets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&(plugin.clone(), host.to_owned()));
    }
}
