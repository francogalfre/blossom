use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::{Request, RequestIdentifier, RequestKind};
use blossom_domain::session::SessionIdentifier;

use super::{NotchState, RequestSource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRequest {
    pub identifier: RequestIdentifier,
    pub session_identifier: SessionIdentifier,
    pub agent: AgentIdentity,
    pub source: RequestSource,
    pub kind: RequestKind,
}

impl PendingRequest {
    pub fn all(state: &NotchState) -> Vec<Self> {
        state
            .requests
            .iter()
            .filter_map(|request| Self::project(state, request))
            .collect()
    }

    pub fn project(state: &NotchState, request: &Request) -> Option<Self> {
        let session = state.session(&request.session_identifier)?;
        let agent = state.agent_of(session)?;

        Some(Self {
            identifier: request.identifier.clone(),
            session_identifier: session.identifier.clone(),
            agent: agent.clone(),
            source: RequestSource::of(state, session, agent),
            kind: request.kind.clone(),
        })
    }

    pub fn description(&self) -> String {
        self.kind.description()
    }
}
