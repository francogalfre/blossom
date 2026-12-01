use blossom_application::plugin;

use super::description::PluginPanelDescription;

#[derive(uniffi::Enum)]
pub enum PluginPanelContent {
    Loading,
    Shown { panel: PluginPanelDescription },
    Unavailable,
}

impl From<plugin::PanelContent> for PluginPanelContent {
    fn from(content: plugin::PanelContent) -> Self {
        match content {
            plugin::PanelContent::Loading => Self::Loading,
            plugin::PanelContent::Shown(panel) => Self::Shown {
                panel: panel.into(),
            },
            plugin::PanelContent::Unavailable => Self::Unavailable,
        }
    }
}
