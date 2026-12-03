use super::{FolderInspection, MadeWorktree, WorktreeCheck, WorktreeFailure};
use crate::acting::Folder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeReport {
    Inspected {
        folder: Folder,
        inspection: FolderInspection,
    },
    Made {
        folder: Folder,
        made: Result<MadeWorktree, WorktreeFailure>,
    },
    Checked {
        folder: Folder,
        check: WorktreeCheck,
    },
    Gone(Folder),
    Removed {
        folder: Folder,
        is_branch_kept: bool,
    },
}
