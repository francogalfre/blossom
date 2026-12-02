use blossom_domain::agent::AgentIdentifier;

use super::AdapterSource;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredAdapter {
    pub source: AdapterSource,
    pub is_enabled: bool,
    pub acting_agents: Vec<AgentIdentifier>,
}
