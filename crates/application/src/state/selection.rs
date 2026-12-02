use blossom_domain::session::SessionIdentifier;

use crate::project::{Project, ProjectName};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeekSelection {
    Session(SessionIdentifier),
    Project(Project),
    Folded(ProjectName),
}
