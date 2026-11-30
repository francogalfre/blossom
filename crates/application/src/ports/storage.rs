use thiserror::Error;

use crate::configuration::Configuration;

pub trait ConfigurationStore {
    fn load(&self) -> Result<Configuration, StorageError>;
}

#[derive(Debug, Error)]
#[error("could not read the configuration at `{location}`: {reason}")]
pub struct StorageError {
    pub location: String,
    pub reason: String,
}
