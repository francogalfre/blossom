use blossom_application::worktree;

use super::GitFault;

#[derive(uniffi::Enum)]
pub enum FolderInspection {
    Offered {
        branch: Option<String>,
        commit: String,
        has_changes: bool,
        has_submodules: bool,
    },
    NotARepository,
    Bare,
    Unborn,
    Midway,
    Unreadable {
        fault: GitFault,
    },
}

impl From<worktree::FolderInspection> for FolderInspection {
    fn from(inspection: worktree::FolderInspection) -> Self {
        match inspection {
            worktree::FolderInspection::Offered(base) => Self::Offered {
                branch: base.branch,
                commit: base.commit,
                has_changes: base.has_changes,
                has_submodules: base.has_submodules,
            },
            worktree::FolderInspection::NotARepository => Self::NotARepository,
            worktree::FolderInspection::Bare => Self::Bare,
            worktree::FolderInspection::Unborn => Self::Unborn,
            worktree::FolderInspection::Midway => Self::Midway,
            worktree::FolderInspection::Unreadable(fault) => Self::Unreadable {
                fault: fault.into(),
            },
        }
    }
}
