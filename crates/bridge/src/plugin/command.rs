use blossom_application::plugin;

#[derive(uniffi::Record)]
pub struct PluginCommand {
    pub identifier: String,
    pub title: String,
}

impl From<plugin::Command> for PluginCommand {
    fn from(command: plugin::Command) -> Self {
        Self {
            identifier: command.identifier.0,
            title: command.title,
        }
    }
}
