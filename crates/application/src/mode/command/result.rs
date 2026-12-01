use blossom_domain::agent::AgentIdentity;

use crate::command::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandResult {
    pub command: Command,
    pub agent: Option<AgentIdentity>,
    pub title: Option<String>,
    pub count: Option<usize>,
    pub is_on: bool,
    pub is_selected: bool,
}
