use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownRequest {
    pub request: PendingRequest,
    pub position: usize,
    pub count: usize,
    pub next: Option<PendingRequest>,
    pub has_opened_by_itself: bool,
    pub returns_to_the_inbox: bool,
}

impl ShownRequest {
    pub fn project(state: &NotchState) -> Option<Self> {
        let pending = PendingRequest::all(state);
        let index = pending
            .iter()
            .position(|request| Some(&request.identifier) == state.shown_request.as_ref())?;
        let next = (pending.len() > 1).then(|| pending[(index + 1) % pending.len()].clone());

        Some(Self {
            request: pending[index].clone(),
            position: index + 1,
            count: pending.len(),
            next,
            has_opened_by_itself: state.has_panel_opened_by_itself,
            returns_to_the_inbox: state.returns_to_the_inbox,
        })
    }
}
