use blossom_application::plugin;

use super::contributions::Contributions;
use super::tile::PluginTile;

#[derive(uniffi::Record)]
pub struct PluginDescription {
    pub tile: PluginTile,
    pub contributions: Contributions,
}

impl From<plugin::PluginDescription> for PluginDescription {
    fn from(description: plugin::PluginDescription) -> Self {
        Self {
            tile: PluginTile::from(&description),
            contributions: description.contributions.into(),
        }
    }
}
