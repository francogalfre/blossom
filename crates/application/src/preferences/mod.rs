mod accent;
mod change;
mod grouping;
mod limit;
mod scheme;
mod screen;
mod shortcut;
mod threshold;

pub use accent::Accent;
pub use change::PreferenceChange;
pub use grouping::PeekGrouping;
pub use limit::LimitThreshold;
pub use scheme::Scheme;
pub use screen::Screen;
pub use shortcut::Shortcut;
pub use threshold::DoneThreshold;

use crate::state::ToastKind;

#[derive(Debug, Clone, PartialEq, Eq)]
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

impl Default for Preferences {
    fn default() -> Self {
        Self {
            opens_at_login: false,
            screen: Screen::default(),
            hides_in_full_screen: true,
            counts_apps_that_fill_the_screen: false,
            hides_until_needed: false,
            scheme: Scheme::default(),
            accent: Accent::default(),
            plays_needs_you_sound: true,
            plays_failed_sound: true,
            plays_done_sound: false,
            plays_haptics: true,
            done_threshold: DoneThreshold::default(),
            limit_threshold: LimitThreshold::default(),
            asks_command_lines_for_limits: false,
            command_shortcut: Shortcut::default(),
            checks_for_updates: false,
            shows_what_requests_would_do: true,
            shows_what_sessions_changed: true,
            peek_grouping: PeekGrouping::default(),
        }
    }
}

impl Preferences {
    pub fn plays_sound_of(&self, kind: ToastKind) -> bool {
        match kind {
            ToastKind::NeedsYou | ToastKind::Limit => self.plays_needs_you_sound,
            ToastKind::Failed => self.plays_failed_sound,
            ToastKind::Done | ToastKind::Alert => self.plays_done_sound,
            ToastKind::Automation => false,
        }
    }

    pub fn apply(&mut self, change: PreferenceChange) {
        match change {
            PreferenceChange::OpensAtLogin(opens_at_login) => self.opens_at_login = opens_at_login,
            PreferenceChange::Screen(screen) => self.screen = screen,
            PreferenceChange::HidesInFullScreen(hides_in_full_screen) => {
                self.hides_in_full_screen = hides_in_full_screen;
            }
            PreferenceChange::CountsAppsThatFillTheScreen(counts_apps_that_fill_the_screen) => {
                self.counts_apps_that_fill_the_screen = counts_apps_that_fill_the_screen;
            }
            PreferenceChange::HidesUntilNeeded(hides_until_needed) => {
                self.hides_until_needed = hides_until_needed;
            }
            PreferenceChange::Scheme(scheme) => self.scheme = scheme,
            PreferenceChange::Accent(accent) => self.accent = accent,
            PreferenceChange::PlaysNeedsYouSound(plays_needs_you_sound) => {
                self.plays_needs_you_sound = plays_needs_you_sound;
            }
            PreferenceChange::PlaysFailedSound(plays_failed_sound) => {
                self.plays_failed_sound = plays_failed_sound;
            }
            PreferenceChange::PlaysDoneSound(plays_done_sound) => {
                self.plays_done_sound = plays_done_sound;
            }
            PreferenceChange::PlaysHaptics(plays_haptics) => self.plays_haptics = plays_haptics,
            PreferenceChange::DoneThreshold(done_threshold) => {
                self.done_threshold = done_threshold;
            }
            PreferenceChange::LimitThreshold(limit_threshold) => {
                self.limit_threshold = limit_threshold;
            }
            PreferenceChange::AsksCommandLinesForLimits(asks_command_lines_for_limits) => {
                self.asks_command_lines_for_limits = asks_command_lines_for_limits;
            }
            PreferenceChange::CommandShortcut(command_shortcut) => {
                self.command_shortcut = command_shortcut;
            }
            PreferenceChange::ChecksForUpdates(checks_for_updates) => {
                self.checks_for_updates = checks_for_updates;
            }
            PreferenceChange::ShowsWhatRequestsWouldDo(shows_what_requests_would_do) => {
                self.shows_what_requests_would_do = shows_what_requests_would_do;
            }
            PreferenceChange::ShowsWhatSessionsChanged(shows_what_sessions_changed) => {
                self.shows_what_sessions_changed = shows_what_sessions_changed;
            }
            PreferenceChange::PeekGrouping(peek_grouping) => self.peek_grouping = peek_grouping,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_cue_follows_its_own_sound_preference() {
        let preferences = Preferences::default();

        assert!(preferences.plays_sound_of(ToastKind::NeedsYou));
        assert!(preferences.plays_sound_of(ToastKind::Failed));
        assert!(!preferences.plays_sound_of(ToastKind::Done));
    }
}
