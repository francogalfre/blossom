use thiserror::Error;

use crate::configuration::{Configuration, ConfiguredAdapter};
use crate::preferences::Preferences;

pub trait ConfigurationStore: Send + Sync {
    fn load(&self) -> Result<Configuration, StorageError>;

    fn save_preferences(&self, preferences: &Preferences);

    fn save_adapters(&self, adapters: &[ConfiguredAdapter]);
}

#[derive(Debug, Error)]
#[error("could not read the configuration at `{location}`: {reason}")]
pub struct StorageError {
    pub location: String,
    pub reason: String,
}
