use std::collections::{BTreeMap, BTreeSet};

use super::{Hooks, IncludedAdapter, Installation, RepositoryListing, Work};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConnectionState {
    pub agents: BTreeMap<IncludedAdapter, AgentConnection>,
    pub unmarked: BTreeSet<IncludedAdapter>,
    pub working: BTreeMap<IncludedAdapter, Work>,
    pub repositories: RepositoryListing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentConnection {
    pub installation: Installation,
    pub hooks: Hooks,
}

impl Default for AgentConnection {
    fn default() -> Self {
        Self {
            installation: Installation::Looking,
            hooks: Hooks::Unknown,
        }
    }
}

impl ConnectionState {
    pub fn of(&self, adapter: IncludedAdapter) -> AgentConnection {
        self.agents.get(&adapter).copied().unwrap_or_default()
    }

    pub fn is_marked(&self, adapter: IncludedAdapter) -> bool {
        self.of(adapter).installation == Installation::Found && !self.unmarked.contains(&adapter)
    }

    pub fn marked(&self) -> Vec<IncludedAdapter> {
        IncludedAdapter::AGENTS
            .into_iter()
            .filter(|&adapter| self.is_marked(adapter))
            .collect()
    }

    pub fn is_working(&self, adapter: IncludedAdapter) -> bool {
        self.working.contains_key(&adapter)
    }
}
