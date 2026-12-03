mod agent;
mod folder;

use agent::OfferedAgent;
use blossom_application::mode;
use folder::OfferedFolder;

use crate::acting::{ActingRefusal, Approval};

#[derive(uniffi::Record)]
pub struct ShownNewSession {
    pub agents: Vec<OfferedAgent>,
    pub folders: Vec<OfferedFolder>,
    pub approval: Approval,
    pub is_starting: bool,
    pub refusal: Option<ActingRefusal>,
}

impl From<mode::ShownNewSession> for ShownNewSession {
    fn from(form: mode::ShownNewSession) -> Self {
        Self {
            agents: form.agents.into_iter().map(OfferedAgent::from).collect(),
            folders: form.folders.into_iter().map(OfferedFolder::from).collect(),
            approval: form.approval.into(),
            is_starting: form.is_starting,
            refusal: form.refusal.map(ActingRefusal::from),
        }
    }
}
