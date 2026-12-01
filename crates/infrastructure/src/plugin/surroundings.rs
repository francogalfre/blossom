use std::path::PathBuf;
use std::sync::Arc;

use blossom_application::plugin::PluginIdentifier;
use blossom_application::ports::CredentialStore;

use super::clock::Clock;
use super::internet::Internet;
use super::local::LocalClock;
use super::memory::CredentialMemory;
use super::network::Network;

#[derive(Clone)]
pub(super) struct Surroundings {
    pub(super) home: Option<PathBuf>,
    pub(super) network: Arc<dyn Network>,
    pub(super) clock: Arc<dyn Clock>,
    pub(super) credentials: Arc<dyn CredentialStore>,
    pub(super) plugin: Option<PluginIdentifier>,
}

impl Default for Surroundings {
    fn default() -> Self {
        Self {
            home: None,
            network: Arc::new(Internet),
            clock: Arc::new(LocalClock),
            credentials: Arc::new(CredentialMemory::default()),
            plugin: None,
        }
    }
}
