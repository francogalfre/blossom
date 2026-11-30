mod identifier;
mod status;

pub use identifier::SessionIdentifier;
pub use status::SessionStatus;

use crate::agent::AgentIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub identifier: SessionIdentifier,
    pub agent_identifier: AgentIdentifier,
    pub status: SessionStatus,
}
