use blossom_domain::agent::AgentIdentifier;

use crate::acting::{ActionIdentifier, Approval, Folder, Refusal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSessionForm {
    pub agent_identifier: Option<AgentIdentifier>,
    pub folder: Option<Folder>,
    pub approval: Approval,
    pub starting: Option<ActionIdentifier>,
    pub refusal: Option<Refusal>,
}

impl NewSessionForm {
    pub fn new(folder: Option<Folder>) -> Self {
        Self {
            agent_identifier: None,
            folder,
            approval: Approval::AskBeforeEdits,
            starting: None,
            refusal: None,
        }
    }
}
