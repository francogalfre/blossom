use super::SessionRow;
use crate::mode::ProjectSummary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRow {
    pub summary: ProjectSummary,
    pub is_selected: bool,
    pub rows: Vec<SessionRow>,
}
