use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::SessionIdentifier;

use super::SessionRow;
use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDetail {
    pub agent: AgentIdentity,
    pub row: SessionRow,
    pub can_be_dismissed: bool,
}

impl SessionDetail {
    pub fn project(state: &NotchState, session_identifier: &SessionIdentifier) -> Option<Self> {
        let session = state.session(session_identifier)?;

        let asks = state
            .requests
            .iter()
            .any(|request| &request.session_identifier == session_identifier);

        Some(Self {
            agent: state.agent_of(session)?.clone(),
            row: SessionRow::project(state, &PendingRequest::all(state), session),
            can_be_dismissed: session.status.is_finished() && !asks,
        })
    }
}
