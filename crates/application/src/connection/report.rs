use super::{Hooks, IncludedAdapter, Installation, RepositoriesFault};
use crate::configuration::AdapterCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionReport {
    Inspected {
        adapter: IncludedAdapter,
        installation: Installation,
        hooks: Hooks,
    },
    Connected {
        adapter: IncludedAdapter,
        command: AdapterCommand,
        hooks: Hooks,
    },
    NotConnected {
        adapter: IncludedAdapter,
        hooks: Hooks,
    },
    Disconnected {
        adapter: IncludedAdapter,
        hooks: Hooks,
    },
    Listed(Result<Vec<String>, RepositoriesFault>),
}
