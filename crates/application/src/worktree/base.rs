use crate::acting::Folder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeBase {
    pub repository: Folder,
    pub within: String,
    pub commit: String,
    pub branch: Option<String>,
    pub has_changes: bool,
    pub has_submodules: bool,
}
