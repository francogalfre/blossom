use blossom_domain::agent::AgentIdentity;

use super::SessionRow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMember {
    pub agent: AgentIdentity,
    pub row: SessionRow,
}
