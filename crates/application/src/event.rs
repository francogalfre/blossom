use blossom_domain::agent::{AgentIdentifier, AgentIdentity};
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{Activity, Session, SessionIdentifier, SessionStatus, Stage};
use blossom_domain::time::EpochMilliseconds;

use crate::adapter::{AdapterIdentifier, StopReason};
use crate::intent::Intent;
use crate::plugin::PluginReport;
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
    SessionBranched {
        session_identifier: SessionIdentifier,
        branch: String,
    },
    StagesUpdated {
        session_identifier: SessionIdentifier,
        stages: Vec<Stage>,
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
        has_unsaved_plugins: bool,
    },
    PluginReported(PluginReport),
    IntentReceived(Intent),
    SignalReceived(Signal),
}
