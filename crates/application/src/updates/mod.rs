mod conditions;
mod refusal;

#[cfg(test)]
mod tests;

pub use conditions::{UPDATE_KEY_MARKER, UpdateConditions};
pub use refusal::UpdateRefusal;

use crate::state::NotchState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Updates {
    Allowed { checks_automatically: bool },
    Refused(UpdateRefusal),
}

impl Updates {
    pub fn of(state: &NotchState) -> Option<Self> {
        let conditions = state.update_conditions.as_ref()?;
        Some(match conditions.refusal() {
            Some(refusal) => Self::Refused(refusal),
            None => Self::Allowed {
                checks_automatically: state.preferences.checks_for_updates,
            },
        })
    }
}
