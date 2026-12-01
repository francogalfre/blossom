use std::collections::BTreeMap;

use thiserror::Error;

use crate::configuration::Configuration;
use crate::plugin::{PluginIdentifier, PluginSettings};
use crate::preferences::Preferences;

pub trait ConfigurationStore: Send + Sync {
    fn load(&self) -> Result<Configuration, StorageError>;

    fn save(&self, preferences: &Preferences);

    fn save_plugins(&self, settings: &BTreeMap<PluginIdentifier, PluginSettings>);
}

#[derive(Debug, Error)]
#[error("could not read the configuration at `{location}`: {reason}")]
pub struct StorageError {
    pub location: String,
    pub reason: String,
}
