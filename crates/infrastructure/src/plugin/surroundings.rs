use std::path::PathBuf;
use std::sync::Arc;

use super::internet::Internet;
use super::network::Network;

#[derive(Clone)]
pub(super) struct Surroundings {
    pub(super) home: Option<PathBuf>,
    pub(super) network: Arc<dyn Network>,
}

impl Default for Surroundings {
    fn default() -> Self {
        Self {
            home: None,
            network: Arc::new(Internet),
        }
    }
}
