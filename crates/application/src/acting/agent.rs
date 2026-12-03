use blossom_domain::agent::AgentIdentity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActingAgent {
    pub agent: AgentIdentity,
    pub is_allowed: bool,
}
