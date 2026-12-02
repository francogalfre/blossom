use blossom_application::mode;

use crate::command::Command;
use crate::ear::Badge;
use crate::project::ProjectSummary;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct CommandResult {
    pub command: Command,
    pub agent: Option<Tile>,
    pub title: Option<String>,
    pub branch: Option<String>,
    pub project: Option<ProjectSummary>,
    pub is_in_project: bool,
    pub badge: Option<Badge>,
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
            branch: result.branch,
            project: result.project.map(ProjectSummary::from),
            is_in_project: result.is_in_project,
            badge: result.priority.and_then(Badge::for_priority),
            count: result
                .count
                .map(|count| u32::try_from(count).unwrap_or(u32::MAX)),
            is_on: result.is_on,
            is_selected: result.is_selected,
        }
    }
}
