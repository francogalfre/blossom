use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{Activity, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use crate::intent::Intent;
use crate::signal::Signal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    AgentAnnounced(AgentIdentity),
    SessionStarted(Session),
    SessionUpdated {
        session_identifier: SessionIdentifier,
        status: SessionStatus,
        reason: Option<String>,
        at: EpochMilliseconds,
    },
    SessionActed {
        session_identifier: SessionIdentifier,
        activity: Option<Activity>,
    },
    SessionTitled {
        session_identifier: SessionIdentifier,
        title: String,
    },
    SessionClosed(SessionIdentifier),
    RequestRaised(Request),
    RequestWithdrawn(RequestIdentifier),
    IntentReceived(Intent),
    SignalReceived(Signal),
}
