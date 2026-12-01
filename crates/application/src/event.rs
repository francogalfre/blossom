use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{Session, SessionIdentifier, SessionStatus, Stage};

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
    StagesUpdated {
        session_identifier: SessionIdentifier,
        stages: Vec<Stage>,
    },
    SessionClosed(SessionIdentifier),
    RequestRaised(Request),
    RequestWithdrawn(RequestIdentifier),
    IntentReceived(Intent),
    SignalReceived(Signal),
}
