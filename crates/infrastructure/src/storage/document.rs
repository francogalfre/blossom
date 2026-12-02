use std::collections::BTreeMap;

use blossom_application::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use blossom_application::package::PackageIdentifier;
use serde::{Deserialize, Serialize};

use super::catalog::CatalogDocument;
use super::plugins::PluginDocument;
use super::preferences::PreferencesDocument;
use crate::plugin::naming::is_identifier;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    package: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    command: Option<String>,
    #[serde(default)]
    arguments: Vec<String>,
    #[serde(default = "enabled_unless_said")]
    enabled: bool,
}

impl AdapterDocument {
    pub(super) fn names(&self, source: &AdapterSource) -> bool {
        ConfiguredAdapter::try_from(self).is_ok_and(|adapter| &adapter.source == source)
    }
}

impl From<&ConfiguredAdapter> for AdapterDocument {
    fn from(adapter: &ConfiguredAdapter) -> Self {
        let (package, command, arguments) = match &adapter.source {
            AdapterSource::Package {
                identifier,
                arguments,
            } => (Some(identifier.0.clone()), None, arguments.clone()),
            AdapterSource::Command(command) => (
                None,
                Some(command.program.clone()),
                command.arguments.clone(),
            ),
        };
        Self {
            package,
            command,
            arguments,
            enabled: adapter.is_enabled,
        }
    }
}

impl TryFrom<&AdapterDocument> for ConfiguredAdapter {
    type Error = String;

    fn try_from(document: &AdapterDocument) -> Result<Self, Self::Error> {
        let source = match (&document.package, &document.command) {
            (Some(identifier), None) if is_identifier(identifier) => AdapterSource::Package {
                identifier: PackageIdentifier(identifier.clone()),
                arguments: document.arguments.clone(),
            },
            (None, Some(program)) => AdapterSource::Command(AdapterCommand {
                program: program.clone(),
                arguments: document.arguments.clone(),
            }),
            _ => {
                return Err(
                    "an adapter names exactly one of `package`, an identifier, and `command`"
                        .to_owned(),
                );
            }
        };
        Ok(Self {
            source,
            is_enabled: document.enabled,
        })
    }
}

fn enabled_unless_said() -> bool {
    true
}
