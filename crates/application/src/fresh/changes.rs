use blossom_domain::agent::AgentIdentity;

use super::{NewSessionChoice, WorkPlace};
use crate::acting::{ActionAnswer, ActionIdentifier, Folder, Refusal};
use crate::adapter::AdapterStatus;
use crate::project::ProjectName;
use crate::state::{NotchState, PanelForm, PeekSelection};

pub(crate) fn offered_agents(state: &NotchState) -> Vec<&AgentIdentity> {
    state
        .adapters
        .iter()
        .filter(|adapter| adapter.status == AdapterStatus::Running)
        .flat_map(|adapter| {
            adapter.agent_identifiers.iter().filter(|agent_identifier| {
                adapter.acting_agents.contains(agent_identifier)
                    && state.acting.capabilities_of(agent_identifier).can_start
            })
        })
        .filter_map(|agent_identifier| {
            state
                .agents
                .iter()
                .find(|agent| &agent.identifier == agent_identifier)
        })
        .collect()
}

pub(crate) fn is_offered(state: &NotchState) -> bool {
    !offered_agents(state).is_empty()
}

pub(crate) fn folder_of_the_selection(state: &NotchState) -> Option<Folder> {
    let name = match state.peek_selection.as_ref()? {
        PeekSelection::Session(session_identifier) => {
            match ProjectName::of(state.session(session_identifier)?) {
                ProjectName::Unknown => {
                    return state.acting.owned.get(session_identifier).cloned();
                }
                known => known,
            }
        }
        PeekSelection::Project(project) => ProjectName::Known(project.name.clone()),
        PeekSelection::Folded(name) => name.clone(),
    };
    let folders: Vec<&Folder> = name
        .sessions(state)
        .filter_map(|session| state.acting.owned.get(&session.identifier))
        .collect();
    state
        .acting
        .folders
        .iter()
        .find(|remembered| folders.contains(remembered))
        .or_else(|| folders.first().copied())
        .cloned()
}

pub(crate) fn choose(state: &mut NotchState, choice: NewSessionChoice) {
    let is_offered = match &choice {
        NewSessionChoice::Agent(agent_identifier) => offered_agents(state)
            .iter()
            .any(|agent| &agent.identifier == agent_identifier),
        NewSessionChoice::Folder(_)
        | NewSessionChoice::Approval(_)
        | NewSessionChoice::WorkPlace(_) => true,
    };
    let Some(PanelForm::NewSession(form)) = &mut state.panel else {
        return;
    };
    if form.making.is_some() {
        return;
    }
    form.refusal = None;
    form.worktree_failure = None;
    match choice {
        NewSessionChoice::Agent(agent_identifier) => {
            if is_offered {
                form.agent_identifier = Some(agent_identifier);
            }
        }
        NewSessionChoice::Folder(path) => match Folder::chosen(&path) {
            Some(folder) if form.folder.as_ref() != Some(&folder) => {
                form.folder = Some(folder);
                form.inspection = None;
                form.work_place = WorkPlace::Folder;
            }
            Some(_) => {}
            None => form.refusal = Some(Refusal::UnusableFolder),
        },
        NewSessionChoice::Approval(approval) => form.approval = approval,
        NewSessionChoice::WorkPlace(work_place) => {
            if work_place == WorkPlace::Folder || form.base().is_some() {
                form.work_place = work_place;
            }
        }
    }
}

pub(crate) fn follow_the_start(state: &mut NotchState, started: Result<ActionIdentifier, Refusal>) {
    let Some(PanelForm::NewSession(form)) = &mut state.panel else {
        return;
    };
    form.starting = started.ok();
    form.refusal = started.err();
    form.worktree_failure = None;
}

pub(crate) fn has_started(
    state: &mut NotchState,
    action_identifier: ActionIdentifier,
    answer: &ActionAnswer,
) -> bool {
    let refusal = match answer {
        ActionAnswer::Started(session_identifier) if state.acting.is_owned(session_identifier) => {
            None
        }
        ActionAnswer::Started(_) => Some(Refusal::Unknown),
        ActionAnswer::Refused(refusal) => Some(*refusal),
        ActionAnswer::Ended | ActionAnswer::Closed => return false,
    };
    let Some(PanelForm::NewSession(form)) = &mut state.panel else {
        return false;
    };
    if form.starting != Some(action_identifier) {
        return false;
    }
    form.starting = None;
    form.refusal = refusal;
    refusal.is_none()
}

pub(crate) fn follow(state: &mut NotchState) {
    let awaited = &state.acting.awaited;
    let Some(PanelForm::NewSession(form)) = &mut state.panel else {
        return;
    };
    let is_lost = form
        .starting
        .is_some_and(|starting| !awaited.iter().any(|action| action.identifier == starting));
    if is_lost {
        form.starting = None;
        form.refusal = Some(Refusal::Lost);
    }
}
