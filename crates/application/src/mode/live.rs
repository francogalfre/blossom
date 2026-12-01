use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::{Progress, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSession {
    pub agent: AgentIdentity,
    pub activity: Option<String>,
    pub progress: Option<Progress>,
    pub since: EpochMilliseconds,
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

        let activity = session.activity.as_ref();

        Some(Self {
            agent: state.agent_of(session)?.clone(),
            activity: activity
                .map(|activity| activity.description.clone())
                .or_else(|| session.title.clone()),
            progress: activity.and_then(|activity| activity.progress),
            since: session.since,
        })
    }
}
