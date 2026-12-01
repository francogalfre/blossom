use std::path::PathBuf;

use blossom_application::plugin::{
    self, CommandIdentifier, FolderName, PluginIdentifier, SettingKey,
};

use super::capability::PluginCapability;

#[derive(uniffi::Enum)]
pub enum PluginIntent {
    Enable {
        plugin_identifier: String,
    },
    Disable {
        plugin_identifier: String,
    },
    Install {
        path: String,
    },
    Remove {
        plugin_identifier: String,
    },
    RunCommand {
        plugin_identifier: String,
        command_identifier: String,
    },
    OpenPanel {
        plugin_identifier: String,
    },
    ClosePanel,
    Grant {
        plugin_identifier: String,
        capability: PluginCapability,
    },
    Revoke {
        plugin_identifier: String,
        capability: PluginCapability,
    },
    ChooseFolder {
        plugin_identifier: String,
        folder: String,
        path: String,
    },
    ForgetFolder {
        plugin_identifier: String,
        folder: String,
    },
    ForgetCredential {
        plugin_identifier: String,
        host: String,
    },
    ChangeSetting {
        plugin_identifier: String,
        key: String,
        value: String,
    },
}

impl From<PluginIntent> for plugin::PluginIntent {
    fn from(intent: PluginIntent) -> Self {
        match intent {
            PluginIntent::Enable { plugin_identifier } => {
                Self::Enable(PluginIdentifier(plugin_identifier))
            }
            PluginIntent::Disable { plugin_identifier } => {
                Self::Disable(PluginIdentifier(plugin_identifier))
            }
            PluginIntent::Install { path } => Self::Install(PathBuf::from(path)),
            PluginIntent::Remove { plugin_identifier } => {
                Self::Remove(PluginIdentifier(plugin_identifier))
            }
            PluginIntent::RunCommand {
                plugin_identifier,
                command_identifier,
            } => Self::RunCommand {
                plugin: PluginIdentifier(plugin_identifier),
                command: CommandIdentifier(command_identifier),
            },
            PluginIntent::OpenPanel { plugin_identifier } => {
                Self::OpenPanel(PluginIdentifier(plugin_identifier))
            }
            PluginIntent::ClosePanel => Self::ClosePanel,
            PluginIntent::Grant {
                plugin_identifier,
                capability,
            } => Self::Grant {
                plugin: PluginIdentifier(plugin_identifier),
                capability: capability.into(),
            },
            PluginIntent::Revoke {
                plugin_identifier,
                capability,
            } => Self::Revoke {
                plugin: PluginIdentifier(plugin_identifier),
                capability: capability.into(),
            },
            PluginIntent::ChooseFolder {
                plugin_identifier,
                folder,
                path,
            } => Self::ChooseFolder {
                plugin: PluginIdentifier(plugin_identifier),
                folder: FolderName(folder),
                path: PathBuf::from(path),
            },
            PluginIntent::ForgetFolder {
                plugin_identifier,
                folder,
            } => Self::ForgetFolder {
                plugin: PluginIdentifier(plugin_identifier),
                folder: FolderName(folder),
            },
            PluginIntent::ForgetCredential {
                plugin_identifier,
                host,
            } => Self::ForgetCredential {
                plugin: PluginIdentifier(plugin_identifier),
                host,
            },
            PluginIntent::ChangeSetting {
                plugin_identifier,
                key,
                value,
            } => Self::ChangeSetting {
                plugin: PluginIdentifier(plugin_identifier),
                key: SettingKey(key),
                value,
            },
        }
    }
}
