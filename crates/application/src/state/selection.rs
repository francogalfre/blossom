use blossom_domain::session::SessionIdentifier;

use crate::project::Project;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeekSelection {
    Session(SessionIdentifier),
    Project(Project),
}
