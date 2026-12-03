use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use super::Approval;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActingIntent {
    Allow {
        agent_identifier: AgentIdentifier,
        is_allowed: bool,
    },
    Start {
        agent_identifier: AgentIdentifier,
        folder: String,
        approval: Approval,
        prompt: String,
        worktree_name: String,
    },
    Reply {
        session_identifier: SessionIdentifier,
        prompt: String,
    },
    Unqueue {
        session_identifier: SessionIdentifier,
        prompt: String,
    },
    Cancel(SessionIdentifier),
    Close(SessionIdentifier),
    Forget(String),
}
