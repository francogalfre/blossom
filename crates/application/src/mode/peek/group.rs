use blossom_domain::agent::AgentIdentity;

use super::SessionRow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeekGroup {
    pub agent: AgentIdentity,
    pub rows: Vec<SessionRow>,
}
