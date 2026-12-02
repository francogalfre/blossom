use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use super::{Approval, Folder, Prompt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionRequest {
    Start {
        agent_identifier: AgentIdentifier,
        folder: Folder,
        approval: Approval,
        prompt: Prompt,
    },
    Prompt {
        session_identifier: SessionIdentifier,
        prompt: Prompt,
    },
    Close(SessionIdentifier),
}
