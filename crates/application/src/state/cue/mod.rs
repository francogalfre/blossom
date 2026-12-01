mod kind;

pub use kind::CueKind;

use super::ToastKind;
use crate::preferences::Preferences;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cue {
    pub number: u64,
    pub kind: CueKind,
}

impl Cue {
    pub fn sound(&self, preferences: &Preferences) -> Option<ToastKind> {
        self.kind
            .sound()
            .filter(|kind| preferences.plays_sound_of(*kind))
    }
}
