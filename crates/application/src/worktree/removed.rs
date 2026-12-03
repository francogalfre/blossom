use super::WorktreeName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovedWorktree {
    pub name: WorktreeName,
    pub is_branch_kept: bool,
}
