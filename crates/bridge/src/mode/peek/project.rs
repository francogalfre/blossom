use blossom_application::mode;

use super::row::SessionRow;
use crate::project::ProjectSummary;

#[derive(uniffi::Record)]
pub struct ProjectRow {
    pub summary: ProjectSummary,
    pub is_selected: bool,
    pub rows: Vec<SessionRow>,
}

impl From<mode::ProjectRow> for ProjectRow {
    fn from(project: mode::ProjectRow) -> Self {
        Self {
            summary: project.summary.into(),
            is_selected: project.is_selected,
            rows: project.rows.into_iter().map(SessionRow::from).collect(),
        }
    }
}
