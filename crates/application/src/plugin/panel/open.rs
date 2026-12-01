use super::PanelContent;
use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenPanel {
    pub plugin: PluginIdentifier,
    pub content: PanelContent,
}
