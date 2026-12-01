use crate::plugin::{PluginIdentifier, Secret};

pub trait CredentialStore: Send + Sync {
    fn read(&self, plugin: &PluginIdentifier, host: &str) -> Option<Secret>;

    fn write(&self, plugin: &PluginIdentifier, host: &str, secret: &Secret) -> bool;

    fn delete(&self, plugin: &PluginIdentifier, host: &str);
}
