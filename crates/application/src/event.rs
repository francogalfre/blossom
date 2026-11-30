use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::Request;
use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

use crate::intent::Intent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    AgentAnnounced(AgentIdentity),
    SessionStarted(Session),
    SessionUpdated {
        session_identifier: SessionIdentifier,
        status: SessionStatus,
    },
    RequestRaised(Request),
    IntentReceived(Intent),
}
