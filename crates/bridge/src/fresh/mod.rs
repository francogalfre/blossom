use blossom_application::fresh;
use blossom_domain::agent::AgentIdentifier;

use crate::acting::Approval;

#[derive(uniffi::Enum)]
pub enum NewSessionChoice {
    Agent { agent_identifier: String },
    Folder { folder: String },
    Approval { approval: Approval },
}

impl From<NewSessionChoice> for fresh::NewSessionChoice {
    fn from(choice: NewSessionChoice) -> Self {
        match choice {
            NewSessionChoice::Agent { agent_identifier } => {
                Self::Agent(AgentIdentifier(agent_identifier))
            }
            NewSessionChoice::Folder { folder } => Self::Folder(folder),
            NewSessionChoice::Approval { approval } => Self::Approval(approval.into()),
        }
    }
}
