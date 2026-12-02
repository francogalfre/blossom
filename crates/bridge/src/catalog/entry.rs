use blossom_application::catalog::{CatalogEntry, Standing};
use blossom_application::plugin::PluginRegistry;

use super::standing::CatalogStanding;
use crate::plugin::PluginTile;

const REPOSITORY: &str = "https://github.com/galfrevn/blossom";

#[derive(uniffi::Record)]
pub struct CatalogPlugin {
    pub identifier: String,
    pub tile: PluginTile,
    pub version: String,
    pub description: String,
    pub network: Vec<String>,
    pub sends: Vec<String>,
    pub tokens: Vec<String>,
    pub sends_with_token: Vec<String>,
    pub files: Vec<String>,
    pub folders: Vec<String>,
    pub settings: Vec<String>,
    pub hidden: Vec<String>,
    pub has_indicator: bool,
    pub commands: Vec<String>,
    pub has_panel: bool,
    pub has_passed: bool,
    pub size: u64,
    pub readme: String,
    pub standing: CatalogStanding,
    #[uniffi(default = false)]
    pub asks_for_alerts: bool,
}

impl CatalogPlugin {
    pub(super) fn of(entry: &CatalogEntry, commit: &str, plugins: &PluginRegistry) -> Self {
        Self {
            identifier: entry.identifier.0.clone(),
            tile: PluginTile::named(&entry.display_name, entry.logo.as_ref()),
            version: entry.version.clone(),
            description: entry.description.clone(),
            network: entry.asks.hosts.iter().cloned().collect(),
            sends: entry.asks.sends.iter().cloned().collect(),
            tokens: entry
                .credentials
                .iter()
                .map(|credential| credential.host.clone())
                .collect(),
            sends_with_token: entry.asks.sends_with_credential.iter().cloned().collect(),
            files: entry.asks.paths.iter().cloned().collect(),
            folders: entry
                .folders
                .iter()
                .map(|folder| folder.0.clone())
                .collect(),
            settings: entry.settings.iter().map(|key| key.0.clone()).collect(),
            hidden: entry.hidden.clone(),
            has_indicator: entry.contributions.has_indicator,
            commands: entry
                .contributions
                .commands
                .iter()
                .map(|command| command.title.clone())
                .collect(),
            has_panel: entry.contributions.has_panel,
            has_passed: entry.has_passed,
            size: entry.size,
            readme: format!(
                "{REPOSITORY}/blob/{commit}/plugins/{}/README.md",
                entry.identifier.0
            ),
            standing: Standing::of(entry, plugins).into(),
            asks_for_alerts: entry.asks_for_alerts,
        }
    }
}
