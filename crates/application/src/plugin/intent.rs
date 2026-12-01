use std::path::PathBuf;

use super::{Capability, CommandIdentifier, FolderName, PluginIdentifier, SettingKey};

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
    ChooseFolder {
        plugin: PluginIdentifier,
        folder: FolderName,
        path: PathBuf,
    },
    ForgetFolder {
        plugin: PluginIdentifier,
        folder: FolderName,
    },
    ForgetCredential {
        plugin: PluginIdentifier,
        host: String,
    },
    ChangeSetting {
        plugin: PluginIdentifier,
        key: SettingKey,
        value: String,
    },
    ClosePanel,
}
