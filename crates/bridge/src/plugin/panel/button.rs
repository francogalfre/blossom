use blossom_application::plugin;

#[derive(uniffi::Record)]
pub struct PluginButton {
    pub label: String,
    pub command_identifier: String,
}

impl From<plugin::Button> for PluginButton {
    fn from(button: plugin::Button) -> Self {
        Self {
            label: button.label,
            command_identifier: button.command.0,
        }
    }
}
