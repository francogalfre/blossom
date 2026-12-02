mod capability;
mod command;
mod contributions;
mod credential;
mod description;
mod failure;
mod folder;
mod grant;
mod indicator;
mod intent;
mod panel;
mod permission;
mod rejection;
mod setting;
mod status;
mod tile;
mod timer;

#[cfg(test)]
mod tests;

use blossom_application::plugin::{InstalledPlugin, PluginRegistry};
use credential::PluginCredential;
pub use credential::PluginUnkeptCredential;
use failure::PluginFailure;
use folder::PluginFolder;
pub use folder::PluginRefusedFolder;
pub use grant::PluginGrant;
use indicator::PluginIndicator;
pub use intent::PluginIntent;
pub use panel::PluginPanel;
use permission::PluginPermission;
pub use rejection::PluginRejection;
pub use setting::PluginRefusedSetting;
use setting::PluginSetting;
use status::PluginStatus;
pub(crate) use tile::PluginTile;

#[derive(uniffi::Record)]
pub struct Plugin {
    pub identifier: String,
    pub is_enabled: bool,
    pub status: PluginStatus,
    pub indicator: Option<PluginIndicator>,
    pub unavailability: Option<PluginFailure>,
    pub permissions: Vec<PluginPermission>,
    #[uniffi(default = [])]
    pub folders: Vec<PluginFolder>,
    #[uniffi(default = [])]
    pub settings: Vec<PluginSetting>,
    #[uniffi(default = [])]
    pub credentials: Vec<PluginCredential>,
    #[uniffi(default = None)]
    pub revocation: Option<String>,
    #[uniffi(default = 0)]
    pub kept_length: u64,
}

impl Plugin {
    pub fn all(registry: &PluginRegistry) -> Vec<Self> {
        registry
            .installed
            .iter()
            .map(|plugin| Self::from_installed(plugin, registry))
            .collect()
    }

    fn from_installed(plugin: &InstalledPlugin, registry: &PluginRegistry) -> Self {
        Self {
            identifier: plugin.identifier.0.clone(),
            is_enabled: registry.is_enabled(&plugin.identifier),
            status: plugin.status.clone().into(),
            indicator: plugin
                .indicator
                .clone()
                .map(|indicator| PluginIndicator::of(indicator, plugin.timer)),
            unavailability: plugin.unavailability.clone().map(PluginFailure::from),
            permissions: plugin.asks().map_or_else(Vec::new, |asks| {
                let alerts = registry
                    .description(&plugin.identifier)
                    .filter(|description| description.asks_for_alerts)
                    .map(|_| registry.is_alerting(&plugin.identifier));
                PluginPermission::all(asks, &registry.access(&plugin.identifier), alerts)
            }),
            folders: registry.description(&plugin.identifier).map_or_else(
                Vec::new,
                |description| {
                    PluginFolder::all(&description.folders, &registry.access(&plugin.identifier))
                },
            ),
            settings: registry.description(&plugin.identifier).map_or_else(
                Vec::new,
                |description| {
                    let chosen = registry
                        .settings
                        .get(&plugin.identifier)
                        .map(|settings| settings.values.clone())
                        .unwrap_or_default();
                    PluginSetting::all(&description.settings, &chosen)
                },
            ),
            credentials: registry.description(&plugin.identifier).map_or_else(
                Vec::new,
                |description| {
                    let kept = registry
                        .settings
                        .get(&plugin.identifier)
                        .map(|settings| settings.credentials.clone())
                        .unwrap_or_default();
                    PluginCredential::all(&description.credentials, &kept)
                },
            ),
            revocation: registry
                .revocation(&plugin.identifier)
                .map(|revocation| revocation.reason.clone()),
            kept_length: registry
                .records
                .get(&plugin.identifier)
                .map_or(0, |record| {
                    u64::try_from(record.kept.len()).unwrap_or(u64::MAX)
                }),
        }
    }
}
