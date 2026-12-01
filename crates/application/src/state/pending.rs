use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::{PermissionOption, Request, RequestIdentifier, RequestKind};
use blossom_domain::session::SessionIdentifier;

use super::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRequest {
    pub identifier: RequestIdentifier,
    pub session_identifier: SessionIdentifier,
    pub agent: AgentIdentity,
    pub description: String,
    pub options: Vec<PermissionOption>,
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
        let RequestKind::Permission(permission) = &request.kind else {
            return None;
        };
        let session = state.session(&request.session_identifier)?;

        Some(Self {
            identifier: request.identifier.clone(),
            session_identifier: session.identifier.clone(),
            agent: state.agent_of(session)?.clone(),
            description: permission.description.clone(),
            options: permission.options.clone(),
        })
    }
}
