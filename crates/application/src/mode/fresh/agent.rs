use blossom_domain::agent::AgentIdentity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedAgent {
    pub agent: AgentIdentity,
    pub is_chosen: bool,
}
