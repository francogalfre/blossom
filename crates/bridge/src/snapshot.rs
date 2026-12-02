use blossom_application::adapter::AdapterSummary;
use blossom_application::connection;
use blossom_application::mode;
use blossom_application::state::{self, NotchState};
use blossom_application::updates;

use crate::adapter::Adapter;
use crate::catalog::{AdapterCatalog, PluginCatalog};
use crate::connection::{AvailableAdapter, RepositoryListing};
use crate::cue::Cue;
use crate::ear::Ear;
use crate::mode::Mode;
use crate::plugin::{
    Plugin, PluginGrant, PluginRefusedFolder, PluginRefusedSetting, PluginRejection,
    PluginUnkeptCredential,
};
use crate::preferences::Preferences;
use crate::updates::Updates;

#[derive(uniffi::Record)]
pub struct Snapshot {
    pub mode: Mode,
    pub ear: Ear,
    pub cue: Option<Cue>,
    pub tap: Option<Cue>,
    pub preferences: Preferences,
    pub adapters: Vec<Adapter>,
    pub has_unsaved_configuration: bool,
    #[uniffi(default = [])]
    pub plugins: Vec<Plugin>,
    #[uniffi(default = [])]
    pub plugin_grants: Vec<PluginGrant>,
    #[uniffi(default = None)]
    pub plugin_rejection: Option<PluginRejection>,
    #[uniffi(default = 0)]
    pub plugin_indicator_round: u64,
    #[uniffi(default = None)]
    pub plugin_refused_folder: Option<PluginRefusedFolder>,
    #[uniffi(default = None)]
    pub plugin_refused_setting: Option<PluginRefusedSetting>,
    #[uniffi(default = None)]
    pub plugin_unkept_credential: Option<PluginUnkeptCredential>,
    pub catalog: PluginCatalog,
    pub adapter_catalog: AdapterCatalog,
    #[uniffi(default = false)]
    pub keeps_the_keys_where_the_panel_was: bool,
    #[uniffi(default = [])]
    pub available_adapters: Vec<AvailableAdapter>,
    pub repositories: RepositoryListing,
    #[uniffi(default = None)]
    pub updates: Option<Updates>,
}

impl From<&NotchState> for Snapshot {
    fn from(notch_state: &NotchState) -> Self {
        let mode = mode::Mode::from(notch_state);
        let keeps_the_keys_where_the_panel_was = mode.keeps_the_keys_where_the_panel_was();
        Self {
            mode: mode.into(),
            ear: state::Ear::from(notch_state).into(),
            cue: Cue::latest(notch_state),
            tap: Cue::of_the_latest_tap(notch_state),
            preferences: Preferences::from(&notch_state.preferences),
            adapters: AdapterSummary::all(notch_state)
                .into_iter()
                .map(Adapter::from)
                .collect(),
            has_unsaved_configuration: notch_state.has_unsaved_configuration(),
            plugins: Plugin::all(&notch_state.plugins),
            plugin_grants: PluginGrant::all(&notch_state.plugins),
            plugin_rejection: notch_state
                .plugins
                .rejection
                .clone()
                .map(PluginRejection::from),
            plugin_indicator_round: notch_state.plugins.indicator_round,
            plugin_refused_folder: notch_state
                .plugins
                .refused_folder
                .clone()
                .map(PluginRefusedFolder::from),
            plugin_refused_setting: notch_state
                .plugins
                .refused_setting
                .clone()
                .map(PluginRefusedSetting::from),
            plugin_unkept_credential: notch_state
                .plugins
                .unkept_credential
                .clone()
                .map(PluginUnkeptCredential::from),
            catalog: PluginCatalog::from(notch_state),
            adapter_catalog: AdapterCatalog::from(notch_state),
            keeps_the_keys_where_the_panel_was,
            available_adapters: connection::AvailableAdapter::all(notch_state)
                .into_iter()
                .map(AvailableAdapter::from)
                .collect(),
            repositories: notch_state.connections.repositories.clone().into(),
            updates: updates::Updates::of(notch_state).map(Updates::from),
        }
    }
}
