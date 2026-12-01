pub(super) mod block;
mod button;
pub(super) mod content;
mod description;
mod row;

use blossom_application::plugin;
use content::PluginPanelContent;

#[derive(uniffi::Record)]
pub struct PluginPanel {
    pub plugin_identifier: String,
    pub content: PluginPanelContent,
}

impl From<plugin::OpenPanel> for PluginPanel {
    fn from(open: plugin::OpenPanel) -> Self {
        Self {
            plugin_identifier: open.plugin.0,
            content: open.content.into(),
        }
    }
}
