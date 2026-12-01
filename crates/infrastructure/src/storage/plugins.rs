use std::collections::{BTreeMap, BTreeSet};

use blossom_application::plugin::{Access, FolderName, PluginIdentifier, PluginSettings};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct PluginDocument {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    grants: GrantsDocument,
}

#[derive(Default, Serialize, Deserialize)]
struct GrantsDocument {
    #[serde(default)]
    network: BTreeSet<String>,
    #[serde(default)]
    files: BTreeSet<String>,
    #[serde(default)]
    folders: Vec<ChosenFolderDocument>,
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
                    paths: plugin.grants.files,
                    folders: plugin
                        .grants
                        .folders
                        .into_iter()
                        .map(|folder| (FolderName(folder.name), folder.path))
                        .collect(),
                },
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
                },
            };
            (identifier.0.as_str(), plugin)
        })
        .collect()
}
