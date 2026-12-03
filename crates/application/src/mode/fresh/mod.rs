mod agent;
mod folder;

pub use agent::OfferedAgent;
pub use folder::OfferedFolder;

use crate::acting::{Approval, Refusal};
use crate::fresh::NewSessionForm;
use crate::fresh::changes::offered_agents;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownNewSession {
    pub agents: Vec<OfferedAgent>,
    pub folders: Vec<OfferedFolder>,
    pub approval: Approval,
    pub is_starting: bool,
    pub refusal: Option<Refusal>,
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
            is_starting: form.starting.is_some(),
            refusal: form.refusal,
        }
    }
}
