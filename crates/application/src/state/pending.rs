use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::{PermissionOption, Request, RequestIdentifier, RequestKind};

use super::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRequest {
    pub identifier: RequestIdentifier,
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

    fn project(state: &NotchState, request: &Request) -> Option<Self> {
        let RequestKind::Permission(permission) = &request.kind else {
            return None;
        };
        let session = state
            .sessions
            .iter()
            .find(|session| session.identifier == request.session_identifier)?;
        let agent = state
            .agents
            .iter()
            .find(|agent| agent.identifier == session.agent_identifier)?;

        Some(Self {
            identifier: request.identifier.clone(),
            agent: agent.clone(),
            description: permission.description.clone(),
            options: permission.options.clone(),
        })
    }
}
