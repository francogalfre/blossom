mod ear;
mod pending;

pub use ear::Ear;
pub use pending::PendingRequest;

use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::{Request, RequestIdentifier};
use blossom_domain::session::Session;

use crate::preferences::Preferences;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotchState {
    pub agents: Vec<AgentIdentity>,
    pub sessions: Vec<Session>,
    pub requests: Vec<Request>,
    pub preferences: Preferences,
}

impl NotchState {
    pub fn is_pending(&self, request_identifier: &RequestIdentifier) -> bool {
        self.requests
            .iter()
            .any(|request| &request.identifier == request_identifier)
    }
}
