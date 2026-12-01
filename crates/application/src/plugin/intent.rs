use std::path::PathBuf;

use super::{Capability, CommandIdentifier, PluginIdentifier};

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
    Grant {
        plugin: PluginIdentifier,
        capability: Capability,
    },
    Revoke {
        plugin: PluginIdentifier,
        capability: Capability,
    },
    ClosePanel,
}
