use std::path::PathBuf;
use std::sync::Arc;

use super::clock::Clock;
use super::internet::Internet;
use super::local::LocalClock;
use super::network::Network;

#[derive(Clone)]
pub(super) struct Surroundings {
    pub(super) home: Option<PathBuf>,
    pub(super) network: Arc<dyn Network>,
    pub(super) clock: Arc<dyn Clock>,
}

impl Default for Surroundings {
    fn default() -> Self {
        Self {
            home: None,
            network: Arc::new(Internet),
            clock: Arc::new(LocalClock),
        }
    }
}
