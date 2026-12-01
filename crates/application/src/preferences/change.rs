use super::{Accent, Scheme, Screen};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreferenceChange {
    OpensAtLogin(bool),
    Screen(Screen),
    HidesInFullScreen(bool),
    HidesUntilNeeded(bool),
    Scheme(Scheme),
    Accent(Accent),
    PlaysNeedsYouSound(bool),
    PlaysFailedSound(bool),
    PlaysDoneSound(bool),
    PlaysHaptics(bool),
}
