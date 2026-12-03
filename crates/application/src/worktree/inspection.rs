use super::{GitFault, WorktreeBase};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderInspection {
    Offered(WorktreeBase),
    NotARepository,
    Bare,
    Unborn,
    Midway,
    Unreadable(GitFault),
}
