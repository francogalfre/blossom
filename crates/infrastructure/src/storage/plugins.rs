use std::collections::{BTreeMap, BTreeSet};

use blossom_application::plugin::{
    Access, FolderName, PluginIdentifier, PluginSettings, SettingKey, is_setting_value,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct PluginDocument {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    grants: GrantsDocument,
    #[serde(default)]
    settings: Vec<SettingDocument>,
    #[serde(default)]
    credentials: BTreeSet<String>,
}

#[derive(Serialize, Deserialize)]
struct SettingDocument {
    key: String,
    value: String,
}

#[derive(Default, Serialize, Deserialize)]
struct GrantsDocument {
    #[serde(default)]
    network: BTreeSet<String>,
    #[serde(default)]
    sends: BTreeSet<String>,
    #[serde(default)]
    files: BTreeSet<String>,
    #[serde(default)]
    folders: Vec<ChosenFolderDocument>,
    #[serde(default)]
    credentialed: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    alerts: bool,
}

#[derive(Serialize, Deserialize)]
struct ChosenFolderDocument {
    name: String,
    path: String,
}

pub(super) fn settings(
    document: BTreeMap<String, PluginDocument>,
) -> BTreeMap<PluginIdentifier, PluginSettings> {
    document
        .into_iter()
        .map(|(identifier, plugin)| {
            let settings = PluginSettings {
                is_enabled: plugin.enabled,
                granted: Access {
                    hosts: plugin.grants.network,
                    sends: plugin.grants.sends,
                    paths: plugin.grants.files,
                    folders: plugin
                        .grants
                        .folders
                        .into_iter()
                        .map(|folder| (FolderName(folder.name), folder.path))
                        .collect(),
                    settings: Default::default(),
                    sends_with_credential: plugin.grants.credentialed,
                    credentials: Default::default(),
                },
                credentials: plugin.credentials,
                is_alerting: plugin.grants.alerts,
                values: plugin
                    .settings
                    .into_iter()
                    .filter(|setting| {
                        !setting.value.trim().is_empty() && is_setting_value(&setting.value)
                    })
                    .map(|setting| (SettingKey(setting.key), setting.value))
                    .collect(),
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
                grants: GrantsDocument {
                    network: settings.granted.hosts.clone(),
                    sends: settings.granted.sends.clone(),
                    files: settings.granted.paths.clone(),
                    folders: settings
                        .granted
                        .folders
                        .iter()
                        .map(|(name, path)| ChosenFolderDocument {
                            name: name.0.clone(),
                            path: path.clone(),
                        })
                        .collect(),
                    credentialed: settings.granted.sends_with_credential.clone(),
                    alerts: settings.is_alerting,
                },
                credentials: settings.credentials.clone(),
                settings: settings
                    .values
                    .iter()
                    .map(|(key, value)| SettingDocument {
                        key: key.0.clone(),
                        value: value.clone(),
                    })
                    .collect(),
            };
            (identifier.0.as_str(), plugin)
        })
        .collect()
}
