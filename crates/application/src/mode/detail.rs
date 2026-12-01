use blossom_domain::address::WebAddress;
use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::{SessionIdentifier, Stage};

use super::SessionRow;
use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDetail {
    pub agent: AgentIdentity,
    pub row: SessionRow,
    pub can_be_dismissed: bool,
    pub stages: Vec<Stage>,
    pub web_address: Option<WebAddress>,
}

impl SessionDetail {
    pub fn project(state: &NotchState, session_identifier: &SessionIdentifier) -> Option<Self> {
        let session = state.session(session_identifier)?;

        Some(Self {
            agent: state.agent_of(session)?.clone(),
            row: SessionRow::project(state, &PendingRequest::all(state), session),
            can_be_dismissed: session.status.is_finished() && !state.asks(session_identifier),
            stages: session.stages.clone(),
            web_address: session.web_address.clone(),
        })
    }
}
