use super::{GitFault, Keeping};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeCheck {
    Checking,
    Removable,
    Kept(Keeping),
    Removing,
    Unreadable(GitFault),
}
