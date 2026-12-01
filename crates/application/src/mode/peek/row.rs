use blossom_domain::priority::Priority;
use blossom_domain::session::{Session, SessionIdentifier};
use blossom_domain::time::EpochMilliseconds;

use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub identifier: SessionIdentifier,
    pub title: Option<String>,
    pub priority: Priority,
    pub reason: Option<String>,
    pub since: EpochMilliseconds,
    pub is_selected: bool,
}

impl SessionRow {
    pub fn project(state: &NotchState, pending: &[PendingRequest], session: &Session) -> Self {
        let request = pending
            .iter()
            .find(|request| request.session_identifier == session.identifier);
        let asks = state
            .requests
            .iter()
            .any(|request| request.session_identifier == session.identifier);
        let priority = if asks {
            Priority::NeedsYou
        } else {
            session.status.priority()
        };
        let reason = request
            .map(|request| request.description.clone())
            .or_else(|| session.reason.clone());

        Self {
            identifier: session.identifier.clone(),
            title: session.title.clone(),
            priority,
            reason: reason.filter(|_| matches!(priority, Priority::NeedsYou | Priority::Failed)),
            since: session.since,
            is_selected: state.selected_session.as_ref() == Some(&session.identifier),
        }
    }
}
