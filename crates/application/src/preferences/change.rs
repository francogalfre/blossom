use super::{Accent, Scheme, Screen, Shortcut};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreferenceChange {
    OpensAtLogin(bool),
    Screen(Screen),
    HidesInFullScreen(bool),
    CountsAppsThatFillTheScreen(bool),
    HidesUntilNeeded(bool),
    Scheme(Scheme),
    Accent(Accent),
    PlaysNeedsYouSound(bool),
    PlaysFailedSound(bool),
    PlaysDoneSound(bool),
    PlaysHaptics(bool),
    CommandShortcut(Shortcut),
    ChecksForUpdates(bool),
}
