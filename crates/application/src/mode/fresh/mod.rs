mod agent;
mod folder;
mod made;

pub use agent::OfferedAgent;
pub use folder::OfferedFolder;
pub use made::ShownMadeWorktree;

use crate::acting::{Approval, Refusal};
use crate::fresh::changes::offered_agents;
use crate::fresh::{NewSessionForm, WorkPlace};
use crate::state::NotchState;
use crate::worktree::{FolderInspection, MadeWorktree, RemovedWorktree, WorktreeFailure};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownNewSession {
    pub agents: Vec<OfferedAgent>,
    pub folders: Vec<OfferedFolder>,
    pub approval: Approval,
    pub inspection: Option<FolderInspection>,
    pub worktree_place: Option<String>,
    pub work_place: WorkPlace,
    pub is_starting: bool,
    pub is_making_a_worktree: bool,
    pub refusal: Option<Refusal>,
    pub worktree_failure: Option<WorktreeFailure>,
    pub made: Vec<ShownMadeWorktree>,
    pub removed: Option<RemovedWorktree>,
}

impl ShownNewSession {
    pub fn project(state: &NotchState, form: &NewSessionForm) -> Self {
        let offered = offered_agents(state);
        let chosen = form
            .agent_identifier
            .as_ref()
            .filter(|chosen| offered.iter().any(|agent| &agent.identifier == *chosen))
            .or(offered.first().map(|agent| &agent.identifier));
        let picked = form
            .folder
            .as_ref()
            .filter(|picked| !state.acting.folders.contains(picked));

        Self {
            agents: offered
                .iter()
                .map(|agent| OfferedAgent {
                    agent: (*agent).clone(),
                    is_chosen: Some(&agent.identifier) == chosen,
                })
                .collect(),
            folders: picked
                .into_iter()
                .chain(&state.acting.folders)
                .map(|folder| OfferedFolder::project(state, folder, form))
                .collect(),
            approval: form.approval,
            inspection: form.inspection.clone(),
            worktree_place: form
                .base()
                .and_then(|base| MadeWorktree::place(&base.repository))
                .map(|place| place.path().to_owned()),
            work_place: form.work_place,
            is_starting: form.starting.is_some() || form.making.is_some(),
            is_making_a_worktree: form.making.is_some(),
            refusal: form.refusal,
            worktree_failure: form.worktree_failure.clone(),
            made: state
                .worktrees
                .made
                .iter()
                .map(|made| ShownMadeWorktree::project(state, made))
                .collect(),
            removed: state.worktrees.removed.clone(),
        }
    }
}
