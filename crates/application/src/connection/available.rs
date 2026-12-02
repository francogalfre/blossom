use blossom_domain::agent::AgentIdentity;

use super::{AgentConnection, Hooks, IncludedAdapter, Installation};
use crate::configuration::AdapterOrigin;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableAdapter {
    pub adapter: IncludedAdapter,
    pub identity: AgentIdentity,
    pub connection: AgentConnection,
    pub is_working: bool,
}

impl AvailableAdapter {
    pub fn all(state: &NotchState) -> Vec<Self> {
        IncludedAdapter::ALL
            .into_iter()
            .filter(|&adapter| {
                !state
                    .adapters
                    .iter()
                    .any(|configured| configured.origin == AdapterOrigin::Included(adapter))
            })
            .filter(|&adapter| {
                let connection = state.connections.of(adapter);
                connection.installation == Installation::Found
                    || connection.hooks.are_present()
                    || matches!(connection.hooks, Hooks::LeftAlone(_))
                    || state.connections.is_working(adapter)
            })
            .map(|adapter| Self {
                adapter,
                identity: adapter.identity(),
                connection: state.connections.of(adapter),
                is_working: state.connections.is_working(adapter),
            })
            .collect()
    }
}
