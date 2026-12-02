use blossom_domain::agent::AgentIdentity;

use super::PeekEntry;
use crate::mode::ShownLimit;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeekGroup {
    pub agent: AgentIdentity,
    pub session_count: usize,
    pub entries: Vec<PeekEntry>,
    pub limits: Vec<ShownLimit>,
}
