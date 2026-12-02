mod name;
mod summary;

pub use name::ProjectName;
pub use summary::ProjectSummary;

use blossom_application::project;
use blossom_domain::agent::AgentIdentifier;

#[derive(uniffi::Record)]
pub struct Project {
    pub agent_identifier: String,
    pub name: String,
}

impl From<project::Project> for Project {
    fn from(project: project::Project) -> Self {
        Self {
            agent_identifier: project.agent_identifier.0,
            name: project.name,
        }
    }
}

impl From<Project> for project::Project {
    fn from(project: Project) -> Self {
        Self {
            agent_identifier: AgentIdentifier(project.agent_identifier),
            name: project.name,
        }
    }
}
