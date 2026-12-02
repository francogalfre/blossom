use std::collections::BTreeMap;

use blossom_application::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use blossom_application::package::PackageIdentifier;
use serde::{Deserialize, Serialize};

use super::catalog::CatalogDocument;
use super::plugins::PluginDocument;
use super::preferences::PreferencesDocument;

const LONGEST_IDENTIFIER: usize = 64;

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
    pub(super) fn configured(self) -> Option<ConfiguredAdapter> {
        let source = match (self.package, self.command) {
            (Some(package), None) if is_an_identifier(&package) => AdapterSource::Package {
                identifier: PackageIdentifier(package),
                arguments: self.arguments,
            },
            (None, Some(program)) => AdapterSource::Command(AdapterCommand {
                program,
                arguments: self.arguments,
            }),
            _ => return None,
        };
        Some(ConfiguredAdapter {
            source,
            is_enabled: self.enabled,
        })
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

fn is_an_identifier(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= LONGEST_IDENTIFIER
        && name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

fn enabled_unless_said() -> bool {
    true
}
