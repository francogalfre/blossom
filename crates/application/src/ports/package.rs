use std::path::PathBuf;

use crate::configuration::AdapterCommand;
use crate::connection::IncludedAdapter;

pub trait AdapterPackages: Send + Sync {
    fn package(&self, adapter: IncludedAdapter) -> Option<AdapterPackage>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterPackage {
    pub command: AdapterCommand,
    pub hooks: Option<PathBuf>,
}
