use super::GitFault;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeFailure {
    Unoffered,
    Unnamed,
    BranchTaken(String),
    FolderTaken(String),
    Git(GitFault),
}
