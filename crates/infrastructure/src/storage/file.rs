use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use blossom_application::configuration::{AdapterCommand, Configuration};
use blossom_application::ports::{ConfigurationStore, StorageError};

use super::document::ConfigurationDocument;

pub struct FileConfigurationStore {
    path: PathBuf,
}

impl FileConfigurationStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl ConfigurationStore for FileConfigurationStore {
    fn load(&self) -> Result<Configuration, StorageError> {
        let failure = |reason: String| StorageError {
            location: self.path.display().to_string(),
            reason,
        };

        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(Configuration::default());
            }
            Err(error) => return Err(failure(error.to_string())),
        };
        let document: ConfigurationDocument =
            serde_json::from_str(&text).map_err(|error| failure(error.to_string()))?;

        let working_directory = self.path.parent().unwrap_or(Path::new(".")).to_path_buf();
        Ok(Configuration {
            adapters: document
                .adapters
                .into_iter()
                .map(|adapter| AdapterCommand {
                    program: adapter.command,
                    arguments: adapter.arguments,
                    working_directory: working_directory.clone(),
                })
                .collect(),
        })
    }
}
