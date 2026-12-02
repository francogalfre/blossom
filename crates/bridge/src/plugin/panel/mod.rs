pub(super) mod block;
mod button;
pub(super) mod content;
mod description;
mod link;
mod meter;
mod row;
mod timed;

use blossom_application::mode;
use content::PluginPanelContent;

use super::tile::PluginTile;

#[derive(uniffi::Record)]
pub struct PluginPanel {
    pub plugin_identifier: String,
    pub tile: PluginTile,
    pub content: PluginPanelContent,
    pub has_opened_by_itself: bool,
}

impl From<mode::ShownPluginPanel> for PluginPanel {
    fn from(panel: mode::ShownPluginPanel) -> Self {
        Self {
            plugin_identifier: panel.plugin.0,
            tile: PluginTile::from(&panel.description),
            content: panel.content.into(),
            has_opened_by_itself: panel.has_opened_by_itself,
        }
    }
}
