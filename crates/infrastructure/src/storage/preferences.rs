use blossom_application::preferences::{
    Accent, DoneThreshold, LimitThreshold, PeekGrouping, Preferences, Scheme, Screen, Shortcut,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct PreferencesDocument {
    opens_at_login: bool,
    screen: ScreenDocument,
    hides_in_full_screen: bool,
    counts_apps_that_fill_the_screen: bool,
    hides_until_needed: bool,
    scheme: SchemeDocument,
    accent: AccentDocument,
    plays_needs_you_sound: bool,
    plays_failed_sound: bool,
    plays_done_sound: bool,
    plays_haptics: bool,
    done_threshold: DoneThresholdDocument,
    limit_threshold: LimitThresholdDocument,
    asks_command_lines_for_limits: bool,
    command_shortcut: ShortcutDocument,
    checks_for_updates: bool,
    shows_what_requests_would_do: bool,
    shows_what_sessions_changed: bool,
    peek_grouping: PeekGroupingDocument,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum ScreenDocument {
    BuiltIn,
    Main,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum PeekGroupingDocument {
    Agent,
    Project,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum SchemeDocument {
    System,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum AccentDocument {
    Bloom,
    Violet,
    Sky,
    Graphite,
}

#[derive(Serialize, Deserialize)]
struct ShortcutDocument {
    key: String,
    #[serde(default)]
    command: bool,
    #[serde(default)]
    control: bool,
    #[serde(default)]
    option: bool,
    #[serde(default)]
    shift: bool,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(try_from = "u64", into = "u64")]
struct DoneThresholdDocument(DoneThreshold);

impl TryFrom<u64> for DoneThresholdDocument {
    type Error = String;

    fn try_from(seconds: u64) -> Result<Self, Self::Error> {
        DoneThreshold::ALL
            .into_iter()
            .find(|threshold| threshold.least_working_time().as_secs() == seconds)
            .map(Self)
            .ok_or_else(|| format!("{seconds} seconds is not a threshold for done"))
    }
}

impl From<DoneThresholdDocument> for u64 {
    fn from(document: DoneThresholdDocument) -> Self {
        document.0.least_working_time().as_secs()
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
struct LimitThresholdDocument(LimitThreshold);

impl TryFrom<u8> for LimitThresholdDocument {
    type Error = String;

    fn try_from(percent: u8) -> Result<Self, Self::Error> {
        LimitThreshold::ALL
            .into_iter()
            .find(|threshold| threshold.percent().unwrap_or(0) == percent)
            .map(Self)
            .ok_or_else(|| format!("{percent} percent is not a threshold for limits"))
    }
}

impl From<LimitThresholdDocument> for u8 {
    fn from(document: LimitThresholdDocument) -> Self {
        document.0.percent().unwrap_or(0)
    }
}

impl Default for PreferencesDocument {
    fn default() -> Self {
        Self::from(&Preferences::default())
    }
}

impl From<&Preferences> for PreferencesDocument {
    fn from(preferences: &Preferences) -> Self {
        Self {
            opens_at_login: preferences.opens_at_login,
            screen: match preferences.screen {
                Screen::BuiltIn => ScreenDocument::BuiltIn,
                Screen::Main => ScreenDocument::Main,
            },
            hides_in_full_screen: preferences.hides_in_full_screen,
            counts_apps_that_fill_the_screen: preferences.counts_apps_that_fill_the_screen,
            hides_until_needed: preferences.hides_until_needed,
            scheme: match preferences.scheme {
                Scheme::System => SchemeDocument::System,
                Scheme::Light => SchemeDocument::Light,
                Scheme::Dark => SchemeDocument::Dark,
            },
            accent: match preferences.accent {
                Accent::Bloom => AccentDocument::Bloom,
                Accent::Violet => AccentDocument::Violet,
                Accent::Sky => AccentDocument::Sky,
                Accent::Graphite => AccentDocument::Graphite,
            },
            plays_needs_you_sound: preferences.plays_needs_you_sound,
            plays_failed_sound: preferences.plays_failed_sound,
            plays_done_sound: preferences.plays_done_sound,
            plays_haptics: preferences.plays_haptics,
            done_threshold: DoneThresholdDocument(preferences.done_threshold),
            limit_threshold: LimitThresholdDocument(preferences.limit_threshold),
            asks_command_lines_for_limits: preferences.asks_command_lines_for_limits,
            command_shortcut: ShortcutDocument {
                key: preferences.command_shortcut.key.clone(),
                command: preferences.command_shortcut.holds_command,
                control: preferences.command_shortcut.holds_control,
                option: preferences.command_shortcut.holds_option,
                shift: preferences.command_shortcut.holds_shift,
            },
            checks_for_updates: preferences.checks_for_updates,
            shows_what_requests_would_do: preferences.shows_what_requests_would_do,
            shows_what_sessions_changed: preferences.shows_what_sessions_changed,
            peek_grouping: match preferences.peek_grouping {
                PeekGrouping::Agent => PeekGroupingDocument::Agent,
                PeekGrouping::Project => PeekGroupingDocument::Project,
            },
        }
    }
}

impl From<PreferencesDocument> for Preferences {
    fn from(document: PreferencesDocument) -> Self {
        Self {
            opens_at_login: document.opens_at_login,
            screen: match document.screen {
                ScreenDocument::BuiltIn => Screen::BuiltIn,
                ScreenDocument::Main => Screen::Main,
            },
            hides_in_full_screen: document.hides_in_full_screen,
            counts_apps_that_fill_the_screen: document.counts_apps_that_fill_the_screen,
            hides_until_needed: document.hides_until_needed,
            scheme: match document.scheme {
                SchemeDocument::System => Scheme::System,
                SchemeDocument::Light => Scheme::Light,
                SchemeDocument::Dark => Scheme::Dark,
            },
            accent: match document.accent {
                AccentDocument::Bloom => Accent::Bloom,
                AccentDocument::Violet => Accent::Violet,
                AccentDocument::Sky => Accent::Sky,
                AccentDocument::Graphite => Accent::Graphite,
            },
            plays_needs_you_sound: document.plays_needs_you_sound,
            plays_failed_sound: document.plays_failed_sound,
            plays_done_sound: document.plays_done_sound,
            plays_haptics: document.plays_haptics,
            done_threshold: document.done_threshold.0,
            limit_threshold: document.limit_threshold.0,
            asks_command_lines_for_limits: document.asks_command_lines_for_limits,
            command_shortcut: Shortcut {
                key: document.command_shortcut.key,
                holds_command: document.command_shortcut.command,
                holds_control: document.command_shortcut.control,
                holds_option: document.command_shortcut.option,
                holds_shift: document.command_shortcut.shift,
            },
            checks_for_updates: document.checks_for_updates,
            shows_what_requests_would_do: document.shows_what_requests_would_do,
            shows_what_sessions_changed: document.shows_what_sessions_changed,
            peek_grouping: match document.peek_grouping {
                PeekGroupingDocument::Agent => PeekGrouping::Agent,
                PeekGroupingDocument::Project => PeekGrouping::Project,
            },
        }
    }
}
