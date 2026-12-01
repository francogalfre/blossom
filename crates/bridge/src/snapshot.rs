use blossom_application::state::{self, NotchState};

use crate::ear::Ear;
use crate::preferences::Preferences;
use crate::request::PendingRequest;

#[derive(uniffi::Record)]
pub struct Snapshot {
    pub ear: Ear,
    pub requests: Vec<PendingRequest>,
    pub preferences: Preferences,
}

impl From<&NotchState> for Snapshot {
    fn from(notch_state: &NotchState) -> Self {
        Self {
            ear: state::Ear::from(notch_state).into(),
            requests: state::PendingRequest::all(notch_state)
                .into_iter()
                .map(PendingRequest::from)
                .collect(),
            preferences: Preferences::from(&notch_state.preferences),
        }
    }
}
