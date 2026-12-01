use std::path::PathBuf;

use blossom_application::plugin::{self, CommandIdentifier, PluginIdentifier};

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
        }
    }
}
