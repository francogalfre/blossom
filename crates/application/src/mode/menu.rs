use crate::state::NotchState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Menu {
    pub finished_count: usize,
    pub hides_until_needed: bool,
}

impl Menu {
    pub fn project(state: &NotchState) -> Self {
        Self {
            finished_count: state
                .sessions
                .iter()
                .filter(|session| session.status.is_finished())
                .count(),
            hides_until_needed: state.preferences.hides_until_needed,
        }
    }
}
