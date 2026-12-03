use blossom_domain::priority::Priority;
use blossom_domain::session::{Progress, Session, SessionIdentifier, Stage};
use blossom_domain::time::EpochMilliseconds;

use super::ActivityLine;
use crate::mode::CurrentStage;
use crate::state::{NotchState, PeekSelection, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub identifier: SessionIdentifier,
    pub title: Option<String>,
    pub branch: Option<String>,
    pub priority: Priority,
    pub reason: Option<String>,
    pub activity: Option<ActivityLine>,
    pub since: EpochMilliseconds,
    pub progress: Option<Progress>,
    pub subagents: Option<u32>,
    pub stages: Vec<Stage>,
    pub stage: Option<CurrentStage>,
    pub is_selected: bool,
}

impl SessionRow {
    pub fn project(state: &NotchState, pending: &[PendingRequest], session: &Session) -> Self {
        let request = pending
            .iter()
            .find(|request| request.session_identifier == session.identifier);
        let priority = state.priority_of(session);
        let reason = request
            .map(PendingRequest::description)
            .or_else(|| session.reason.clone());

        Self {
            identifier: session.identifier.clone(),
            title: session.name(),
            branch: session.branch.clone(),
            priority,
            reason: reason.filter(|_| matches!(priority, Priority::NeedsYou | Priority::Failed)),
            activity: ActivityLine::of(session, priority),
            since: session.since,
            progress: session
                .activity
                .as_ref()
                .and_then(|activity| activity.progress)
                .filter(|_| priority == Priority::Routine),
            subagents: Some(session.running_subagents)
                .filter(|running| *running > 0 && priority == Priority::Routine),
            stages: session.stages.clone(),
            stage: match priority {
                Priority::Failed => CurrentStage::stopped(session),
                Priority::Done => None,
                Priority::Routine | Priority::NeedsYou => CurrentStage::of(session),
            },
            is_selected: state.peek_selection
                == Some(PeekSelection::Session(session.identifier.clone())),
        }
    }

    pub fn selection(&self) -> (PeekSelection, bool) {
        (
            PeekSelection::Session(self.identifier.clone()),
            self.is_selected,
        )
    }
}
