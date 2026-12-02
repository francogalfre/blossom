use super::{ProjectRow, SessionRow};
use crate::state::PeekSelection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeekEntry {
    Session(SessionRow),
    Project(ProjectRow),
}

impl PeekEntry {
    pub fn selections(&self) -> Vec<(PeekSelection, bool)> {
        match self {
            Self::Session(row) => vec![row.selection()],
            Self::Project(project) => {
                let header = (
                    PeekSelection::Project(project.summary.project.clone()),
                    project.is_selected,
                );
                [header]
                    .into_iter()
                    .chain(project.rows.iter().map(SessionRow::selection))
                    .collect()
            }
        }
    }
}
