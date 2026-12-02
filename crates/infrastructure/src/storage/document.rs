use std::collections::BTreeMap;

use blossom_application::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use blossom_application::package::PackageIdentifier;
use blossom_domain::agent::AgentIdentifier;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::introduction::IntroductionDocument;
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
    pub catalog: Option<Value>,
    #[serde(default)]
    pub introduction: Option<IntroductionDocument>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    acting: Vec<String>,
}

impl AdapterDocument {
    pub(super) fn names(&self, source: &AdapterSource) -> bool {
        self.source().as_ref() == Ok(source)
    }

    fn source(&self) -> Result<AdapterSource, String> {
        match (&self.package, &self.command) {
            (Some(package), None) => Ok(AdapterSource::Package {
                identifier: PackageIdentifier(package.clone()),
                arguments: self.arguments.clone(),
            }),
            (None, Some(command)) => Ok(AdapterSource::Command(AdapterCommand {
                program: command.clone(),
                arguments: self.arguments.clone(),
            })),
            _ => Err("an adapter names either a package or a command".to_owned()),
        }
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
            acting: adapter
                .acting_agents
                .iter()
                .map(|agent| agent.0.clone())
                .collect(),
        }
    }
}

impl TryFrom<AdapterDocument> for ConfiguredAdapter {
    type Error = String;

    fn try_from(document: AdapterDocument) -> Result<Self, Self::Error> {
        Ok(Self {
            source: document.source()?,
            is_enabled: document.enabled,
            acting_agents: document.acting.into_iter().map(AgentIdentifier).collect(),
        })
    }
}

fn enabled_unless_said() -> bool {
    true
}
