use blossom_application::mode;

use super::member::ProjectMember;
use crate::project::ProjectName;

#[derive(uniffi::Record)]
pub struct PeekProject {
    pub name: ProjectName,
    pub branch: Option<String>,
    pub session_count: u32,
    pub is_folded: bool,
    pub is_open: bool,
    pub is_selected: bool,
    pub finished_at_epoch_milliseconds: Option<u64>,
    pub members: Vec<ProjectMember>,
}

impl From<mode::PeekProject> for PeekProject {
    fn from(project: mode::PeekProject) -> Self {
        Self {
            name: project.name.into(),
            branch: project.branch,
            session_count: u32::try_from(project.session_count).unwrap_or(u32::MAX),
            is_folded: project.is_folded,
            is_open: project.is_open,
            is_selected: project.is_selected,
            finished_at_epoch_milliseconds: project.finished_at.map(|finished| finished.0),
            members: project
                .members
                .into_iter()
                .map(ProjectMember::from)
                .collect(),
        }
    }
}
