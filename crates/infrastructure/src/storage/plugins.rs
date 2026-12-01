use std::collections::BTreeMap;

use blossom_application::plugin::{PluginIdentifier, PluginSettings};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct PluginDocument {
    #[serde(default)]
    enabled: bool,
}

pub(super) fn settings(
    document: BTreeMap<String, PluginDocument>,
) -> BTreeMap<PluginIdentifier, PluginSettings> {
    document
        .into_iter()
        .map(|(identifier, plugin)| {
            let settings = PluginSettings {
                is_enabled: plugin.enabled,
            };
            (PluginIdentifier(identifier), settings)
        })
        .collect()
}

pub(super) fn document(
    settings: &BTreeMap<PluginIdentifier, PluginSettings>,
) -> BTreeMap<&str, PluginDocument> {
    settings
        .iter()
        .map(|(identifier, settings)| {
            let plugin = PluginDocument {
                enabled: settings.is_enabled,
            };
            (identifier.0.as_str(), plugin)
        })
        .collect()
}
