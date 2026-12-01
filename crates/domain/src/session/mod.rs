mod identifier;
mod status;

pub use identifier::SessionIdentifier;
pub use status::SessionStatus;

use crate::agent::AgentIdentifier;
use crate::time::EpochMilliseconds;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub identifier: SessionIdentifier,
    pub agent_identifier: AgentIdentifier,
    pub status: SessionStatus,
    pub title: Option<String>,
    pub reason: Option<String>,
    pub since: EpochMilliseconds,
}
