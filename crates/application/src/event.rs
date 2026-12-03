use blossom_domain::agent::{AgentIdentifier, AgentIdentity};
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::{
    Activity, Changes, PlanEntry, Session, SessionIdentifier, SessionStatus, Stage, Terminal,
};
use blossom_domain::time::EpochMilliseconds;

use crate::acting::{ActionAnswer, ActionIdentifier, Capabilities};
use crate::adapter::{AdapterIdentifier, StopReason};
use crate::catalog::CatalogReport;
use crate::connection::ConnectionReport;
use crate::intent::Intent;
use crate::limits::{LimitsReading, LimitsSource};
use crate::package::PackageReport;
use crate::plugin::PluginReport;
use crate::signal::Signal;
use crate::worktree::WorktreeReport;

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
    SessionProjectNamed {
        session_identifier: SessionIdentifier,
        project: String,
    },
    SessionPlaced {
        session_identifier: SessionIdentifier,
        terminal: Terminal,
    },
    StagesUpdated {
        session_identifier: SessionIdentifier,
        stages: Vec<Stage>,
    },
    SubagentsCounted {
        session_identifier: SessionIdentifier,
        running: u32,
    },
    SessionContextChanged {
        session_identifier: SessionIdentifier,
        context: Vec<String>,
    },
    SessionPlanned {
        session_identifier: SessionIdentifier,
        entries: Vec<PlanEntry>,
        at: EpochMilliseconds,
    },
    SessionPrinted {
        session_identifier: SessionIdentifier,
        text: String,
        is_cut: bool,
    },
    SessionClosed(SessionIdentifier),
    LimitsOffered {
        agent_identifier: AgentIdentifier,
        source: LimitsSource,
    },
    LimitsRead {
        agent_identifier: AgentIdentifier,
        reading: LimitsReading,
        at: EpochMilliseconds,
    },
    ChangesOffered {
        agent_identifier: AgentIdentifier,
    },
    ChangesRead {
        session_identifier: SessionIdentifier,
        changes: Option<Changes>,
    },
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
    CapabilitiesDeclared {
        agent_identifier: AgentIdentifier,
        capabilities: Capabilities,
    },
    ActionAnswered {
        action_identifier: ActionIdentifier,
        answer: ActionAnswer,
    },
    ConfigurationSaveEnded {
        has_unsaved_preferences: bool,
        has_unsaved_adapters: bool,
        has_unsaved_plugins: bool,
    },
    PluginReported(PluginReport),
    CatalogReported(CatalogReport),
    ConnectionReported(ConnectionReport),
    PackageReported(PackageReport),
    WorktreeReported(WorktreeReport),
    IntentReceived(Intent),
    SignalReceived(Signal),
}
