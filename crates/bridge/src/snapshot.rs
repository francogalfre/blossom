use blossom_application::mode;
use blossom_application::state::{self, NotchState};

use crate::ear::Ear;
use crate::mode::Mode;
use crate::preferences::Preferences;

#[derive(uniffi::Record)]
pub struct Snapshot {
    pub mode: Mode,
    pub ear: Ear,
    pub preferences: Preferences,
}

impl From<&NotchState> for Snapshot {
    fn from(notch_state: &NotchState) -> Self {
        Self {
            mode: mode::Mode::from(notch_state).into(),
            ear: state::Ear::from(notch_state).into(),
            preferences: Preferences::from(&notch_state.preferences),
        }
    }
}
