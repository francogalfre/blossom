use blossom_application::worktree;

#[derive(uniffi::Record)]
pub struct RemovedWorktree {
    pub name: String,
    pub branch: String,
    pub is_branch_kept: bool,
}

impl From<worktree::RemovedWorktree> for RemovedWorktree {
    fn from(removed: worktree::RemovedWorktree) -> Self {
        Self {
            name: removed.name.text().to_owned(),
            branch: removed.name.branch(),
            is_branch_kept: removed.is_branch_kept,
        }
    }
}
