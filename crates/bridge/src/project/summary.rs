use blossom_application::mode;

use super::Project;
use crate::ear::Badge;
use crate::stage::CurrentStage;

#[derive(uniffi::Record)]
pub struct ProjectSummary {
    pub project: Project,
    pub session_count: u32,
    pub is_run: bool,
    pub badge: Option<Badge>,
    pub stage: Option<CurrentStage>,
    pub failed_count: u32,
    pub is_open: bool,
}

impl From<mode::ProjectSummary> for ProjectSummary {
    fn from(summary: mode::ProjectSummary) -> Self {
        Self {
            project: summary.project.into(),
            session_count: u32::try_from(summary.session_count).unwrap_or(u32::MAX),
            is_run: summary.is_run,
            badge: Badge::for_priority(summary.priority),
            stage: summary.stage.map(CurrentStage::from),
            failed_count: u32::try_from(summary.failed_count).unwrap_or(u32::MAX),
            is_open: summary.is_open,
        }
    }
}
