use blossom_domain::priority::Priority;
use blossom_domain::session::Session;

use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectName {
    Known(String),
    Unknown,
}

impl ProjectName {
    pub fn of(session: &Session) -> Self {
        session.project.clone().map_or(Self::Unknown, Self::Known)
    }

    pub fn is_folded(&self, state: &NotchState) -> bool {
        let mut sessions = self.sessions(state).peekable();
        sessions.peek().is_some()
            && sessions.all(|session| state.priority_of(session) == Priority::Done)
    }

    pub fn sessions<'state>(
        &self,
        state: &'state NotchState,
    ) -> impl Iterator<Item = &'state Session> {
        state
            .sessions
            .iter()
            .map(AsRef::as_ref)
            .filter(move |session| Self::of(session) == *self && state.agent_of(session).is_some())
    }
}
