use super::ToastKind;
use crate::preferences::Preferences;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cue {
    pub number: u64,
    pub kind: ToastKind,
}

impl Cue {
    pub fn sound(&self, preferences: &Preferences) -> Option<ToastKind> {
        Some(self.kind).filter(|kind| preferences.plays_sound_of(*kind))
    }
}
