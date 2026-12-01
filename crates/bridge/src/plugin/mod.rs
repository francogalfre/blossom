mod command;
mod contributions;
mod description;
mod failure;
mod intent;
mod rejection;
mod status;

#[cfg(test)]
mod tests;

use blossom_application::plugin::{InstalledPlugin, PluginRegistry};
pub use intent::PluginIntent;
pub use rejection::PluginRejection;
use status::PluginStatus;

#[derive(uniffi::Record)]
pub struct Plugin {
    pub identifier: String,
    pub is_enabled: bool,
    pub status: PluginStatus,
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
        }
    }
}
