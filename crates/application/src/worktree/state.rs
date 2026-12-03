use std::collections::BTreeMap;

use super::{MadeWorktree, RemovedWorktree, WorktreeCheck};
use crate::acting::Folder;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeState {
    pub made: Vec<MadeWorktree>,
    pub checks: BTreeMap<String, WorktreeCheck>,
    pub removed: Option<RemovedWorktree>,
}

impl WorktreeState {
    pub fn made_at(&self, folder: &Folder) -> Option<&MadeWorktree> {
        self.made.iter().find(|made| &made.folder == folder)
    }

    pub fn holding(&self, folder: &Folder) -> Option<&MadeWorktree> {
        self.made.iter().find(|made| made.holds(folder))
    }

    pub fn check_of(&self, made: &MadeWorktree) -> Option<&WorktreeCheck> {
        self.checks.get(made.folder.path())
    }
}
