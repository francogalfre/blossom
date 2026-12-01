use blossom_application::plugin;

use super::command::PluginCommand;

#[derive(uniffi::Record)]
pub struct Contributions {
    pub has_indicator: bool,
    pub commands: Vec<PluginCommand>,
    pub has_panel: bool,
}

impl From<plugin::Contributions> for Contributions {
    fn from(contributions: plugin::Contributions) -> Self {
        Self {
            has_indicator: contributions.has_indicator,
            commands: contributions
                .commands
                .into_iter()
                .map(PluginCommand::from)
                .collect(),
            has_panel: contributions.has_panel,
        }
    }
}
