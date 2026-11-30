mod ear;

pub use ear::Ear;

use blossom_domain::agent::AgentIdentity;
use blossom_domain::request::Request;
use blossom_domain::session::Session;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotchState {
    pub agents: Vec<AgentIdentity>,
    pub sessions: Vec<Session>,
    pub requests: Vec<Request>,
}
