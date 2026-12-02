use std::collections::BTreeMap;

use blossom_application::configuration::{AdapterCommand, AdapterOrigin, ConfiguredAdapter};
use blossom_application::connection::IncludedAdapter;
use serde::{Deserialize, Serialize};

use super::catalog::CatalogDocument;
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
    #[serde(default)]
    pub catalog: CatalogDocument,
}

#[derive(Serialize, Deserialize)]
pub(super) struct AdapterDocument {
    command: String,
    #[serde(default)]
    arguments: Vec<String>,
    #[serde(default = "enabled_unless_said")]
    enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    package: Option<String>,
}

impl AdapterDocument {
    pub(super) fn names(&self, command: &AdapterCommand) -> bool {
        self.command == command.program && self.arguments == command.arguments
    }
}

impl From<&ConfiguredAdapter> for AdapterDocument {
    fn from(adapter: &ConfiguredAdapter) -> Self {
        Self {
            command: adapter.command.program.clone(),
            arguments: adapter.command.arguments.clone(),
            enabled: adapter.is_enabled,
            package: match adapter.origin {
                AdapterOrigin::Included(included) => Some(included.name().to_owned()),
                AdapterOrigin::Own => None,
            },
        }
    }
}

impl From<AdapterDocument> for ConfiguredAdapter {
    fn from(document: AdapterDocument) -> Self {
        Self {
            command: AdapterCommand {
                program: document.command,
                arguments: document.arguments,
            },
            is_enabled: document.enabled,
            origin: document
                .package
                .as_deref()
                .and_then(IncludedAdapter::named)
                .map_or(AdapterOrigin::Own, AdapterOrigin::Included),
        }
    }
}

fn enabled_unless_said() -> bool {
    true
}
