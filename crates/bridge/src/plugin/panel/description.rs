use blossom_application::plugin;

use super::block::PluginBlock;

#[derive(uniffi::Record)]
pub struct PluginPanelDescription {
    pub title: String,
    pub subtitle: Option<String>,
    pub blocks: Vec<PluginBlock>,
}

impl From<plugin::Panel> for PluginPanelDescription {
    fn from(panel: plugin::Panel) -> Self {
        Self {
            title: panel.title,
            subtitle: panel.subtitle,
            blocks: panel.blocks.into_iter().map(PluginBlock::from).collect(),
        }
    }
}
