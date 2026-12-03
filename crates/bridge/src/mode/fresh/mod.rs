mod agent;
mod folder;

use agent::OfferedAgent;
use blossom_application::mode;
use folder::OfferedFolder;

use crate::acting::{ActingRefusal, Approval};
use crate::worktree::{
    FolderInspection, RemovedWorktree, ShownMadeWorktree, WorkPlace, WorktreeFailure,
};

#[derive(uniffi::Record)]
pub struct ShownNewSession {
    pub agents: Vec<OfferedAgent>,
    pub folders: Vec<OfferedFolder>,
    pub approval: Approval,
    pub inspection: Option<FolderInspection>,
    pub worktree_place: Option<String>,
    pub work_place: WorkPlace,
    pub is_starting: bool,
    pub is_making_a_worktree: bool,
    pub refusal: Option<ActingRefusal>,
    pub worktree_failure: Option<WorktreeFailure>,
    pub made: Vec<ShownMadeWorktree>,
    pub removed: Option<RemovedWorktree>,
}

impl From<mode::ShownNewSession> for ShownNewSession {
    fn from(form: mode::ShownNewSession) -> Self {
        Self {
            agents: form.agents.into_iter().map(OfferedAgent::from).collect(),
            folders: form.folders.into_iter().map(OfferedFolder::from).collect(),
            approval: form.approval.into(),
            inspection: form.inspection.map(FolderInspection::from),
            worktree_place: form.worktree_place,
            work_place: form.work_place.into(),
            is_starting: form.is_starting,
            is_making_a_worktree: form.is_making_a_worktree,
            refusal: form.refusal.map(ActingRefusal::from),
            worktree_failure: form.worktree_failure.map(WorktreeFailure::from),
            made: form.made.into_iter().map(ShownMadeWorktree::from).collect(),
            removed: form.removed.map(RemovedWorktree::from),
        }
    }
}
