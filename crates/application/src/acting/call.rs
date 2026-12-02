use super::{ActionIdentifier, Approval, Folder, Prompt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionCall {
    Start {
        action_identifier: ActionIdentifier,
        agent_identifier: String,
        folder: Folder,
        approval: Approval,
    },
    Prompt {
        action_identifier: ActionIdentifier,
        session_identifier: String,
        prompt: Prompt,
    },
    Cancel {
        session_identifier: String,
    },
    Close {
        action_identifier: ActionIdentifier,
        session_identifier: String,
    },
}
