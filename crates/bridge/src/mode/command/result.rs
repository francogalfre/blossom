use blossom_application::mode;

use crate::command::Command;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct CommandResult {
    pub command: Command,
    pub agent: Option<Tile>,
    pub title: Option<String>,
    pub count: Option<u32>,
    pub is_on: bool,
    pub is_selected: bool,
}

impl From<mode::CommandResult> for CommandResult {
    fn from(result: mode::CommandResult) -> Self {
        Self {
            command: result.command.into(),
            agent: result.agent.map(Tile::from),
            title: result.title,
            count: result
                .count
                .map(|count| u32::try_from(count).unwrap_or(u32::MAX)),
            is_on: result.is_on,
            is_selected: result.is_selected,
        }
    }
}
