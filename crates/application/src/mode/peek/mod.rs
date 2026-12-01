mod group;
mod row;

pub use group::PeekGroup;
pub use row::SessionRow;

use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peek {
    pub groups: Vec<PeekGroup>,
    pub has_opened_by_itself: bool,
}

impl Peek {
    pub fn project(state: &NotchState) -> Self {
        let pending = PendingRequest::all(state);
        let groups = state
            .agents
            .iter()
            .map(|agent| PeekGroup {
                agent: agent.clone(),
                rows: state
                    .sessions
                    .iter()
                    .filter(|session| session.agent_identifier == agent.identifier)
                    .map(|session| SessionRow::project(state, &pending, session))
                    .collect(),
            })
            .filter(|group| !group.rows.is_empty())
            .collect();

        Self {
            groups,
            has_opened_by_itself: state.has_panel_opened_by_itself,
        }
    }
}
