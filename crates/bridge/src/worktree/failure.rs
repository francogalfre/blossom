use blossom_application::worktree;

use super::GitFault;

#[derive(uniffi::Enum)]
pub enum WorktreeFailure {
    Unoffered,
    Unnamed,
    BranchTaken { branch: String },
    FolderTaken { folder: String },
    Git { fault: GitFault },
}

impl From<worktree::WorktreeFailure> for WorktreeFailure {
    fn from(failure: worktree::WorktreeFailure) -> Self {
        match failure {
            worktree::WorktreeFailure::Unoffered => Self::Unoffered,
            worktree::WorktreeFailure::Unnamed => Self::Unnamed,
            worktree::WorktreeFailure::BranchTaken(branch) => Self::BranchTaken { branch },
            worktree::WorktreeFailure::FolderTaken(folder) => Self::FolderTaken { folder },
            worktree::WorktreeFailure::Git(fault) => Self::Git {
                fault: fault.into(),
            },
        }
    }
}
