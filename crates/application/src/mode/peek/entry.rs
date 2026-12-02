use super::{ProjectRow, SessionRow};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeekEntry {
    Session(SessionRow),
    Project(ProjectRow),
}
