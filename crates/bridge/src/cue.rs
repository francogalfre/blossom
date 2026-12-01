use blossom_application::state::NotchState;

use crate::ear::Badge;

#[derive(uniffi::Record)]
pub struct Cue {
    pub number: u64,
    pub sound: Option<Badge>,
    pub plays_haptic: bool,
}

impl Cue {
    pub fn latest(notch_state: &NotchState) -> Option<Self> {
        let cue = notch_state.cue?;
        Some(Self {
            number: cue.number,
            sound: cue.sound(&notch_state.preferences).map(Badge::from),
            plays_haptic: notch_state.preferences.plays_haptics,
        })
    }

    pub fn of_the_latest_approval(notch_state: &NotchState) -> Option<Self> {
        (notch_state.approval_count > 0).then_some(Self {
            number: notch_state.approval_count,
            sound: None,
            plays_haptic: notch_state.preferences.plays_haptics,
        })
    }
}
