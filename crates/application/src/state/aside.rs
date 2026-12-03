use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::{Session, SessionIdentifier};
use blossom_domain::time::EpochMilliseconds;

use super::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PutAside {
    pub session_identifier: SessionIdentifier,
    pub since: EpochMilliseconds,
    pub requests: Vec<RequestIdentifier>,
}

impl PutAside {
    pub fn of(state: &NotchState, session: &Session) -> Self {
        Self {
            session_identifier: session.identifier.clone(),
            since: session.since,
            requests: requests_of(state, &session.identifier).cloned().collect(),
        }
    }

    pub fn covers(&self, state: &NotchState, session: &Session) -> bool {
        self.session_identifier == session.identifier
            && self.since == session.since
            && requests_of(state, &session.identifier)
                .all(|request_identifier| self.requests.contains(request_identifier))
    }
}

fn requests_of<'state>(
    state: &'state NotchState,
    session_identifier: &'state SessionIdentifier,
) -> impl Iterator<Item = &'state RequestIdentifier> {
    state
        .requests
        .iter()
        .filter(move |request| &request.session_identifier == session_identifier)
        .map(|request| &request.identifier)
}
