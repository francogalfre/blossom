use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use crate::limits::LimitWindow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastSubject {
    Session(SessionIdentifier),
    Limit {
        agent_identifier: AgentIdentifier,
        window: LimitWindow,
    },
}
