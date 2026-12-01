use crate::state::NotchState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Menu {
    pub dismissible_count: usize,
    pub hides_until_needed: bool,
}

impl Menu {
    pub fn project(state: &NotchState) -> Self {
        Self {
            dismissible_count: state
                .sessions
                .iter()
                .filter(|session| state.can_be_dismissed(session))
                .count(),
            hides_until_needed: state.preferences.hides_until_needed,
        }
    }
}
