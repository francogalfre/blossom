use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

use crate::intent::Intent;
use crate::signal::Signal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    AgentAnnounced(AgentIdentity),
    SessionStarted(Session),
    SessionUpdated {
        session_identifier: SessionIdentifier,
        status: SessionStatus,
    },
    SessionClosed(SessionIdentifier),
    RequestRaised(Request),
    RequestWithdrawn(RequestIdentifier),
    IntentReceived(Intent),
    SignalReceived(Signal),
}
