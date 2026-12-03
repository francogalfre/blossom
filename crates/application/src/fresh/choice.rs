use blossom_domain::agent::AgentIdentifier;

use super::WorkPlace;
use crate::acting::Approval;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewSessionChoice {
    Agent(AgentIdentifier),
    Folder(String),
    Approval(Approval),
    WorkPlace(WorkPlace),
}
