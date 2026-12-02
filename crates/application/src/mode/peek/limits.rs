use blossom_domain::agent::AgentIdentity;

use crate::mode::ShownLimit;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeekLimits {
    pub agent: AgentIdentity,
    pub limits: Vec<ShownLimit>,
}
