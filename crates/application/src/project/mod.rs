mod listing;
mod name;

pub use listing::Listing;
pub use name::ProjectName;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::Session;

use crate::state::NotchState;

const LEAST_GROUPED_SESSIONS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub agent_identifier: AgentIdentifier,
    pub name: String,
}

impl Project {
    pub fn of(session: &Session) -> Option<Self> {
        session.project.clone().map(|name| Self {
            agent_identifier: session.agent_identifier.clone(),
            name,
        })
    }

    pub fn is_grouped(&self, state: &NotchState) -> bool {
        state
            .sessions
            .iter()
            .filter(|session| self.holds(session))
            .count()
            >= LEAST_GROUPED_SESSIONS
    }

    fn holds(&self, session: &Session) -> bool {
        Self::of(session).as_ref() == Some(self)
    }
}
