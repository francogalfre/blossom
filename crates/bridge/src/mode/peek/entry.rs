use blossom_application::mode;

use super::project::ProjectRow;
use super::row::SessionRow;

#[derive(uniffi::Enum)]
pub enum PeekEntry {
    Session { row: SessionRow },
    Project { project: ProjectRow },
}

impl From<mode::PeekEntry> for PeekEntry {
    fn from(entry: mode::PeekEntry) -> Self {
        match entry {
            mode::PeekEntry::Session(row) => Self::Session { row: row.into() },
            mode::PeekEntry::Project(project) => Self::Project {
                project: project.into(),
            },
        }
    }
}
