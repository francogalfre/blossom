use std::path::PathBuf;

use super::{CommandIdentifier, PluginIdentifier};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginIntent {
    Enable(PluginIdentifier),
    Disable(PluginIdentifier),
    Install(PathBuf),
    Remove(PluginIdentifier),
    RunCommand {
        plugin: PluginIdentifier,
        command: CommandIdentifier,
    },
    OpenPanel(PluginIdentifier),
    ClosePanel,
}
