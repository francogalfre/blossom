use super::{Hooks, IncludedAdapter, Installation, RepositoriesFault};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionReport {
    Inspected {
        adapter: IncludedAdapter,
        installation: Installation,
        hooks: Hooks,
    },
    Connected {
        adapter: IncludedAdapter,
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
