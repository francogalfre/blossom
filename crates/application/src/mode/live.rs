use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::{Progress, Session, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::CurrentStage;
use crate::attention::Attention;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSession {
    pub agent: AgentIdentity,
    pub spoken_activity: Option<String>,
    pub progress: Option<Progress>,
    pub since: EpochMilliseconds,
    pub stage: Option<CurrentStage>,
    pub others_working: usize,
}

impl LiveSession {
    pub fn promoted(state: &NotchState) -> Option<Self> {
        let working_sessions: Vec<_> = state
            .sessions
            .iter()
            .filter(|session| {
                session.status == SessionStatus::Working
                    && !state.asks(&session.identifier)
                    && state.agent_of(session).is_some()
            })
            .collect();
        let session = working_sessions
            .iter()
            .filter(|session| !is_run(session) || !does_an_agent_need_you(state))
            .min_by_key(|session| (is_run(session), session.since.0))?;

        Some(Self {
            agent: state.agent_of(session)?.clone(),
            spoken_activity: spoken_activity(session),
            progress: session
                .activity
                .as_ref()
                .and_then(|activity| activity.progress),
            since: session.since,
            stage: CurrentStage::of(session),
            others_working: working_sessions.len() - 1,
        })
    }
}

fn spoken_activity(session: &Session) -> Option<String> {
    if is_run(session) {
        return None;
    }
    session
        .activity
        .as_ref()
        .map(|activity| activity.description.clone())
        .or_else(|| session.name())
}

fn is_run(session: &Session) -> bool {
    !session.stages.is_empty()
}

fn does_an_agent_need_you(state: &NotchState) -> bool {
    state.sessions.iter().any(|session| {
        !is_run(session) && Attention::from(state.priority_of(session)) == Attention::NeedsYou
    })
}
