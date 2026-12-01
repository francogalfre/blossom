use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::SessionStatus;

use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSession {
    pub agent: AgentIdentity,
}

impl LiveSession {
    pub fn promoted(state: &NotchState) -> Option<Self> {
        let mut working_sessions = state.sessions.iter().filter(|session| {
            session.status == SessionStatus::Working && !state.asks(&session.identifier)
        });
        let session = working_sessions.next()?;
        if working_sessions.next().is_some() {
            return None;
        }

        Some(Self {
            agent: state.agent_of(session)?.clone(),
        })
    }
}
