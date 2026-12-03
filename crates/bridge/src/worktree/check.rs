use blossom_application::worktree;

use super::{GitFault, Keeping};

#[derive(uniffi::Enum)]
pub enum WorktreeCheck {
    Checking,
    Removable,
    Kept { keeping: Keeping },
    Removing,
    Unreadable { fault: GitFault },
}

impl From<worktree::WorktreeCheck> for WorktreeCheck {
    fn from(check: worktree::WorktreeCheck) -> Self {
        match check {
            worktree::WorktreeCheck::Checking => Self::Checking,
            worktree::WorktreeCheck::Removable => Self::Removable,
            worktree::WorktreeCheck::Kept(keeping) => Self::Kept {
                keeping: keeping.into(),
            },
            worktree::WorktreeCheck::Removing => Self::Removing,
            worktree::WorktreeCheck::Unreadable(fault) => Self::Unreadable {
                fault: fault.into(),
            },
        }
    }
}
