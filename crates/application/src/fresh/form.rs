use blossom_domain::agent::AgentIdentifier;

use super::WorkPlace;
use crate::acting::{ActionIdentifier, Approval, Folder, Refusal};
use crate::worktree::{FolderInspection, PendingStart, WorktreeBase, WorktreeFailure};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSessionForm {
    pub agent_identifier: Option<AgentIdentifier>,
    pub folder: Option<Folder>,
    pub approval: Approval,
    pub work_place: WorkPlace,
    pub inspection: Option<FolderInspection>,
    pub making: Option<PendingStart>,
    pub starting: Option<ActionIdentifier>,
    pub refusal: Option<Refusal>,
    pub worktree_failure: Option<WorktreeFailure>,
}

impl NewSessionForm {
    pub fn new(folder: Option<Folder>) -> Self {
        Self {
            agent_identifier: None,
            folder,
            approval: Approval::AskBeforeEdits,
            work_place: WorkPlace::Folder,
            inspection: None,
            making: None,
            starting: None,
            refusal: None,
            worktree_failure: None,
        }
    }

    pub fn base(&self) -> Option<&WorktreeBase> {
        match &self.inspection {
            Some(FolderInspection::Offered(base)) => Some(base),
            _ => None,
        }
    }
}
