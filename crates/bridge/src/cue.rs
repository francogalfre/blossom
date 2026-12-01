use blossom_application::state::{CueKind, NotchState};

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
        let sound = match cue.kind {
            CueKind::Said(kind) if notch_state.preferences.plays_sound_of(kind) => {
                Some(kind.into())
            }
            CueKind::Said(_) | CueKind::Approval => None,
        };
        Some(Self {
            number: cue.number,
            sound,
            plays_haptic: notch_state.preferences.plays_haptics,
        })
    }
}
