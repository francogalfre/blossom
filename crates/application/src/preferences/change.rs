use super::{Accent, DoneThreshold, LimitThreshold, PeekGrouping, Scheme, Screen, Shortcut};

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
    DoneThreshold(DoneThreshold),
    LimitThreshold(LimitThreshold),
    AsksCommandLinesForLimits(bool),
    CommandShortcut(Shortcut),
    ChecksForUpdates(bool),
    ShowsWhatRequestsWouldDo(bool),
    ShowsWhatSessionsChanged(bool),
    PeekGrouping(PeekGrouping),
}
