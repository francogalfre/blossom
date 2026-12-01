use crate::plugin::{PanelContent, PluginDescription, PluginIdentifier};
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownPluginPanel {
    pub plugin: PluginIdentifier,
    pub description: PluginDescription,
    pub content: PanelContent,
    pub has_opened_by_itself: bool,
}

impl ShownPluginPanel {
    pub fn project(state: &NotchState, identifier: &PluginIdentifier) -> Option<Self> {
        let open = state
            .plugins
            .panel
            .as_ref()
            .filter(|open| &open.plugin == identifier)?;
        Some(Self {
            plugin: identifier.clone(),
            description: state.plugins.description(identifier)?.clone(),
            content: open.content.clone(),
            has_opened_by_itself: state.has_panel_opened_by_itself,
        })
    }
}
