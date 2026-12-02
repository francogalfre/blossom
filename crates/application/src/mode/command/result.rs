use blossom_domain::agent::AgentIdentity;
use blossom_domain::priority::Priority;

use crate::command::Command;
use crate::mode::ProjectSummary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandResult {
    pub command: Command,
    pub agent: Option<AgentIdentity>,
    pub title: Option<String>,
    pub branch: Option<String>,
    pub project: Option<ProjectSummary>,
    pub is_in_project: bool,
    pub priority: Option<Priority>,
    pub count: Option<usize>,
    pub is_on: bool,
    pub is_selected: bool,
}
