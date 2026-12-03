use super::WorktreeName;
use crate::acting::Folder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeOrder {
    pub folder: Folder,
    pub repository: Folder,
    pub commit: String,
    pub name: WorktreeName,
    pub is_typed: bool,
}
