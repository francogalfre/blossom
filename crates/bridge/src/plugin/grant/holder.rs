use blossom_application::plugin::{PluginIdentifier, PluginRegistry};

#[derive(uniffi::Record)]
pub struct PluginHolder {
    pub identifier: String,
    pub display_name: String,
    pub is_enabled: bool,
}

impl PluginHolder {
    pub fn of(identifier: &PluginIdentifier, registry: &PluginRegistry) -> Self {
        Self {
            identifier: identifier.0.clone(),
            display_name: registry.description(identifier).map_or_else(
                || identifier.0.clone(),
                |description| description.display_name.clone(),
            ),
            is_enabled: registry.is_enabled(identifier),
        }
    }
}
