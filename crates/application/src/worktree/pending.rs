use blossom_domain::agent::AgentIdentifier;

use super::WorktreeOrder;
use crate::acting::{Approval, Prompt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingStart {
    pub agent_identifier: AgentIdentifier,
    pub approval: Approval,
    pub prompt: Prompt,
    pub order: WorktreeOrder,
    pub within: String,
}
