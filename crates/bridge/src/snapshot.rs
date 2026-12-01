use blossom_application::mode;
use blossom_application::state::{self, NotchState};

use crate::cue::Cue;
use crate::ear::Ear;
use crate::mode::Mode;
use crate::plugin::{Plugin, PluginPanel, PluginRejection};
use crate::preferences::Preferences;

#[derive(uniffi::Record)]
pub struct Snapshot {
    pub mode: Mode,
    pub ear: Ear,
    pub cue: Option<Cue>,
    pub preferences: Preferences,
    #[uniffi(default = [])]
    pub plugins: Vec<Plugin>,
    #[uniffi(default = None)]
    pub plugin_rejection: Option<PluginRejection>,
    #[uniffi(default = None)]
    pub plugin_panel: Option<PluginPanel>,
    #[uniffi(default = 0)]
    pub plugin_indicator_round: u64,
}

impl From<&NotchState> for Snapshot {
    fn from(notch_state: &NotchState) -> Self {
        Self {
            mode: mode::Mode::from(notch_state).into(),
            ear: state::Ear::from(notch_state).into(),
            cue: Cue::latest(notch_state),
            preferences: Preferences::from(&notch_state.preferences),
            plugins: Plugin::all(&notch_state.plugins),
            plugin_rejection: notch_state
                .plugins
                .rejection
                .clone()
                .map(PluginRejection::from),
            plugin_panel: notch_state.plugins.panel.clone().map(PluginPanel::from),
            plugin_indicator_round: notch_state.plugins.indicator_round,
        }
    }
}
