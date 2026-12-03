use blossom_application::preferences;

use super::{Accent, DoneThreshold, LimitThreshold, PeekGrouping, Scheme, Screen, Shortcut};

#[derive(uniffi::Enum)]
pub enum PreferenceChange {
    OpensAtLogin {
        opens_at_login: bool,
    },
    Screen {
        screen: Screen,
    },
    HidesInFullScreen {
        hides_in_full_screen: bool,
    },
    CountsAppsThatFillTheScreen {
        counts_apps_that_fill_the_screen: bool,
    },
    HidesUntilNeeded {
        hides_until_needed: bool,
    },
    Scheme {
        scheme: Scheme,
    },
    Accent {
        accent: Accent,
    },
    PlaysNeedsYouSound {
        plays_needs_you_sound: bool,
    },
    PlaysFailedSound {
        plays_failed_sound: bool,
    },
    PlaysDoneSound {
        plays_done_sound: bool,
    },
    PlaysHaptics {
        plays_haptics: bool,
    },
    DoneThreshold {
        done_threshold: DoneThreshold,
    },
    LimitThreshold {
        limit_threshold: LimitThreshold,
    },
    AsksCommandLinesForLimits {
        asks_command_lines_for_limits: bool,
    },
    CommandShortcut {
        shortcut: Shortcut,
    },
    ChecksForUpdates {
        checks_for_updates: bool,
    },
    ShowsWhatRequestsWouldDo {
        shows_what_requests_would_do: bool,
    },
    ShowsWhatSessionsChanged {
        shows_what_sessions_changed: bool,
    },
    PeekGrouping {
        peek_grouping: PeekGrouping,
    },
}

impl From<PreferenceChange> for preferences::PreferenceChange {
    fn from(change: PreferenceChange) -> Self {
        match change {
            PreferenceChange::OpensAtLogin { opens_at_login } => Self::OpensAtLogin(opens_at_login),
            PreferenceChange::Screen { screen } => Self::Screen(screen.into()),
            PreferenceChange::HidesInFullScreen {
                hides_in_full_screen,
            } => Self::HidesInFullScreen(hides_in_full_screen),
            PreferenceChange::CountsAppsThatFillTheScreen {
                counts_apps_that_fill_the_screen,
            } => Self::CountsAppsThatFillTheScreen(counts_apps_that_fill_the_screen),
            PreferenceChange::HidesUntilNeeded { hides_until_needed } => {
                Self::HidesUntilNeeded(hides_until_needed)
            }
            PreferenceChange::Scheme { scheme } => Self::Scheme(scheme.into()),
            PreferenceChange::Accent { accent } => Self::Accent(accent.into()),
            PreferenceChange::PlaysNeedsYouSound {
                plays_needs_you_sound,
            } => Self::PlaysNeedsYouSound(plays_needs_you_sound),
            PreferenceChange::PlaysFailedSound { plays_failed_sound } => {
                Self::PlaysFailedSound(plays_failed_sound)
            }
            PreferenceChange::PlaysDoneSound { plays_done_sound } => {
                Self::PlaysDoneSound(plays_done_sound)
            }
            PreferenceChange::PlaysHaptics { plays_haptics } => Self::PlaysHaptics(plays_haptics),
            PreferenceChange::DoneThreshold { done_threshold } => {
                Self::DoneThreshold(done_threshold.into())
            }
            PreferenceChange::LimitThreshold { limit_threshold } => {
                Self::LimitThreshold(limit_threshold.into())
            }
            PreferenceChange::AsksCommandLinesForLimits {
                asks_command_lines_for_limits,
            } => Self::AsksCommandLinesForLimits(asks_command_lines_for_limits),
            PreferenceChange::CommandShortcut { shortcut } => {
                Self::CommandShortcut(shortcut.into())
            }
            PreferenceChange::ChecksForUpdates { checks_for_updates } => {
                Self::ChecksForUpdates(checks_for_updates)
            }
            PreferenceChange::ShowsWhatRequestsWouldDo {
                shows_what_requests_would_do,
            } => Self::ShowsWhatRequestsWouldDo(shows_what_requests_would_do),
            PreferenceChange::ShowsWhatSessionsChanged {
                shows_what_sessions_changed,
            } => Self::ShowsWhatSessionsChanged(shows_what_sessions_changed),
            PreferenceChange::PeekGrouping { peek_grouping } => {
                Self::PeekGrouping(peek_grouping.into())
            }
        }
    }
}
