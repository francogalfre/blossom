mod accent;
mod change;
mod grouping;
mod limit;
mod scheme;
mod screen;
mod shortcut;
mod threshold;

pub use accent::Accent;
use blossom_application::preferences;
pub use change::PreferenceChange;
pub use grouping::PeekGrouping;
pub use limit::LimitThreshold;
pub use scheme::Scheme;
pub use screen::Screen;
pub use shortcut::Shortcut;
pub use threshold::DoneThreshold;

#[derive(uniffi::Record)]
pub struct Preferences {
    pub opens_at_login: bool,
    pub screen: Screen,
    pub hides_in_full_screen: bool,
    pub counts_apps_that_fill_the_screen: bool,
    pub hides_until_needed: bool,
    pub scheme: Scheme,
    pub accent: Accent,
    pub plays_needs_you_sound: bool,
    pub plays_failed_sound: bool,
    pub plays_done_sound: bool,
    pub plays_haptics: bool,
    pub done_threshold: DoneThreshold,
    pub limit_threshold: LimitThreshold,
    pub asks_command_lines_for_limits: bool,
    pub command_shortcut: Shortcut,
    pub checks_for_updates: bool,
    pub shows_what_requests_would_do: bool,
    pub shows_what_sessions_changed: bool,
    pub peek_grouping: PeekGrouping,
}

impl From<&preferences::Preferences> for Preferences {
    fn from(preferences: &preferences::Preferences) -> Self {
        Self {
            opens_at_login: preferences.opens_at_login,
            screen: preferences.screen.into(),
            hides_in_full_screen: preferences.hides_in_full_screen,
            counts_apps_that_fill_the_screen: preferences.counts_apps_that_fill_the_screen,
            hides_until_needed: preferences.hides_until_needed,
            scheme: preferences.scheme.into(),
            accent: preferences.accent.into(),
            plays_needs_you_sound: preferences.plays_needs_you_sound,
            plays_failed_sound: preferences.plays_failed_sound,
            plays_done_sound: preferences.plays_done_sound,
            plays_haptics: preferences.plays_haptics,
            done_threshold: preferences.done_threshold.into(),
            limit_threshold: preferences.limit_threshold.into(),
            asks_command_lines_for_limits: preferences.asks_command_lines_for_limits,
            command_shortcut: preferences.command_shortcut.clone().into(),
            checks_for_updates: preferences.checks_for_updates,
            shows_what_requests_would_do: preferences.shows_what_requests_would_do,
            shows_what_sessions_changed: preferences.shows_what_sessions_changed,
            peek_grouping: preferences.peek_grouping.into(),
        }
    }
}
