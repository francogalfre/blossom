mod matter;
mod row;

pub use matter::InboxMatter;
pub use row::InboxRow;

use blossom_domain::priority::Priority;

use crate::inbox;
use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inbox {
    pub rows: Vec<InboxRow>,
    pub working_count: usize,
    pub has_opened_by_itself: bool,
}

impl Inbox {
    pub fn project(state: &NotchState) -> Option<Self> {
        let pending = PendingRequest::all(state);
        let rows: Vec<InboxRow> = inbox::items(state)
            .iter()
            .filter_map(|item| InboxRow::project(state, &pending, item))
            .collect();
        let working_count = state
            .sessions
            .iter()
            .filter(|session| state.agent_of(session).is_some())
            .filter(|session| state.priority_of(session) == Priority::Routine)
            .count();

        (!rows.is_empty()).then_some(Self {
            rows,
            working_count,
            has_opened_by_itself: state.has_panel_opened_by_itself,
        })
    }
}
