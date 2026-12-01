use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::{SessionIdentifier, SessionStatus};

use super::CurrentStage;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSession {
    pub agent: AgentIdentity,
    pub stage: Option<CurrentStage>,
}

impl LiveSession {
    pub fn promoted(state: &NotchState) -> Option<Self> {
        let mut working_sessions = state.sessions.iter().filter(|session| {
            session.status == SessionStatus::Working && !asks(state, &session.identifier)
        });
        let session = working_sessions.next()?;
        if working_sessions.next().is_some() {
            return None;
        }

        Some(Self {
            agent: state.agent_of(session)?.clone(),
            stage: CurrentStage::of(session),
        })
    }
}

fn asks(state: &NotchState, session_identifier: &SessionIdentifier) -> bool {
    state
        .requests
        .iter()
        .any(|request| &request.session_identifier == session_identifier)
}
