use super::Command;
use crate::project::Project;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandSearch {
    pub query: String,
    pub selected: Option<Command>,
    pub open_projects: Vec<Project>,
}
