use blossom_application::acting;
use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use super::Approval;

#[derive(uniffi::Enum)]
pub enum ActingIntent {
    Allow {
        agent_identifier: String,
        is_allowed: bool,
    },
    Start {
        agent_identifier: String,
        folder: String,
        approval: Approval,
        prompt: String,
        worktree_name: String,
    },
    Reply {
        session_identifier: String,
        prompt: String,
    },
    Unqueue {
        session_identifier: String,
        prompt: String,
    },
    Cancel {
        session_identifier: String,
    },
    Close {
        session_identifier: String,
    },
    Forget {
        folder: String,
    },
}

impl From<ActingIntent> for acting::ActingIntent {
    fn from(intent: ActingIntent) -> Self {
        match intent {
            ActingIntent::Allow {
                agent_identifier,
                is_allowed,
            } => Self::Allow {
                agent_identifier: AgentIdentifier(agent_identifier),
                is_allowed,
            },
            ActingIntent::Start {
                agent_identifier,
                folder,
                approval,
                prompt,
                worktree_name,
            } => Self::Start {
                agent_identifier: AgentIdentifier(agent_identifier),
                folder,
                approval: approval.into(),
                prompt,
                worktree_name,
            },
            ActingIntent::Reply {
                session_identifier,
                prompt,
            } => Self::Reply {
                session_identifier: SessionIdentifier(session_identifier),
                prompt,
            },
            ActingIntent::Unqueue {
                session_identifier,
                prompt,
            } => Self::Unqueue {
                session_identifier: SessionIdentifier(session_identifier),
                prompt,
            },
            ActingIntent::Cancel { session_identifier } => {
                Self::Cancel(SessionIdentifier(session_identifier))
            }
            ActingIntent::Close { session_identifier } => {
                Self::Close(SessionIdentifier(session_identifier))
            }
            ActingIntent::Forget { folder } => Self::Forget(folder),
        }
    }
}
