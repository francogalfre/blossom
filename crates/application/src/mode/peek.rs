use blossom_domain::agent::AgentIdentity;
use blossom_domain::priority::Priority;
use blossom_domain::session::{Session, SessionIdentifier};
use blossom_domain::time::EpochMilliseconds;

use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peek {
    pub groups: Vec<PeekGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeekGroup {
    pub agent: AgentIdentity,
    pub rows: Vec<SessionRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub identifier: SessionIdentifier,
    pub title: Option<String>,
    pub priority: Priority,
    pub reason: Option<String>,
    pub since: EpochMilliseconds,
    pub is_selected: bool,
}

impl Peek {
    pub fn project(state: &NotchState) -> Self {
        let pending = PendingRequest::all(state);
        let groups = state
            .agents
            .iter()
            .map(|agent| PeekGroup {
                agent: agent.clone(),
                rows: state
                    .sessions
                    .iter()
                    .filter(|session| session.agent_identifier == agent.identifier)
                    .map(|session| SessionRow::project(state, &pending, session))
                    .collect(),
            })
            .filter(|group| !group.rows.is_empty())
            .collect();

        Self { groups }
    }
}

impl SessionRow {
    fn project(state: &NotchState, pending: &[PendingRequest], session: &Session) -> Self {
        let request = pending
            .iter()
            .find(|request| request.session_identifier == session.identifier);
        let asks = state
            .requests
            .iter()
            .any(|request| request.session_identifier == session.identifier);

        Self {
            identifier: session.identifier.clone(),
            title: session.title.clone(),
            priority: if asks {
                Priority::NeedsYou
            } else {
                session.status.priority()
            },
            reason: request
                .map(|request| request.description.clone())
                .or_else(|| session.reason.clone()),
            since: session.since,
            is_selected: state.selected_session.as_ref() == Some(&session.identifier),
        }
    }
}
