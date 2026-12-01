use blossom_application::state::NotchState;

use crate::ear::Badge;

#[derive(uniffi::Record)]
pub struct Cue {
    pub number: u64,
    pub badge: Badge,
    pub plays_sound: bool,
    pub plays_haptic: bool,
}

impl Cue {
    pub fn latest(notch_state: &NotchState) -> Option<Self> {
        let cue = notch_state.cue?;
        Some(Self {
            number: cue.number,
            badge: cue.kind.into(),
            plays_sound: notch_state.preferences.plays_sound_of(cue.kind),
            plays_haptic: notch_state.preferences.plays_haptics,
        })
    }
}
