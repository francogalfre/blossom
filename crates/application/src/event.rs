use blossom_domain::agent::{AgentIdentifier, AgentIdentity};
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

use crate::adapter::{AdapterIdentifier, StopReason};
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
    AdapterConnected {
        adapter_identifier: AdapterIdentifier,
        display_name: String,
        agent_identifiers: Vec<AgentIdentifier>,
    },
    SessionClaimed {
        adapter_identifier: AdapterIdentifier,
        session_identifier: SessionIdentifier,
    },
    AdapterStopped {
        adapter_identifier: AdapterIdentifier,
        reason: StopReason,
    },
    ConfigurationSaveEnded {
        has_unsaved_preferences: bool,
        has_unsaved_adapters: bool,
    },
    IntentReceived(Intent),
    SignalReceived(Signal),
}
