use std::collections::BTreeMap;

use serde::Deserialize;

use super::plugins::PluginDocument;
use super::preferences::PreferencesDocument;

#[derive(Deserialize)]
pub(super) struct ConfigurationDocument {
    #[serde(default)]
    pub adapters: Vec<AdapterDocument>,
    #[serde(default)]
    pub preferences: PreferencesDocument,
    #[serde(default)]
    pub plugins: BTreeMap<String, PluginDocument>,
}

#[derive(Deserialize)]
pub(super) struct AdapterDocument {
    pub command: String,
    #[serde(default)]
    pub arguments: Vec<String>,
}
