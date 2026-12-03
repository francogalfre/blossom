use blossom_domain::agent::AgentIdentifier;

use super::limits::MOST_MADE_WORKTREES;
use super::{
    FolderInspection, MadeWorktree, PendingStart, RemovedWorktree, WorktreeCheck, WorktreeFailure,
    WorktreeName, WorktreeOrder, WorktreeReport,
};
use crate::acting::{self, Approval, Folder, Prompt, Refusal};
use crate::fresh::{self, WorkPlace};
use crate::state::{NotchState, PanelForm};

pub(crate) fn is_chosen(state: &NotchState) -> bool {
    state
        .new_session_form()
        .is_some_and(|form| form.work_place == WorkPlace::NewWorktree)
}

pub(crate) fn make(
    state: &mut NotchState,
    agent_identifier: AgentIdentifier,
    folder: Folder,
    approval: Approval,
    prompt: Prompt,
    typed: &str,
) {
    if let Err(refusal) = acting::changes::may_start(state, &agent_identifier) {
        fresh::changes::follow_the_start(state, Err(refusal));
        return;
    }
    let Some(PanelForm::NewSession(form)) = &mut state.panel else {
        return;
    };
    form.refusal = None;
    let base = form
        .base()
        .filter(|_| form.folder.as_ref() == Some(&folder))
        .cloned();
    let Some(base) = base else {
        form.worktree_failure = Some(WorktreeFailure::Unoffered);
        return;
    };
    let is_typed = !typed.trim().is_empty();
    let name = if is_typed {
        WorktreeName::of(typed)
    } else {
        Some(WorktreeName::proposed(prompt.text()))
    };
    let Some(name) = name.filter(|name| MadeWorktree::folder_of(&base.repository, name).is_some())
    else {
        form.worktree_failure = Some(WorktreeFailure::Unnamed);
        return;
    };
    form.worktree_failure = None;
    form.making = Some(PendingStart {
        agent_identifier,
        approval,
        prompt,
        order: WorktreeOrder {
            folder,
            repository: base.repository,
            commit: base.commit,
            name,
            is_typed,
        },
        within: base.within,
    });
}

pub(crate) fn remove(state: &mut NotchState, path: &str) {
    if state.new_session_form().is_none() {
        return;
    }
    let Some(made) = state
        .worktrees
        .made
        .iter()
        .find(|made| made.folder.path() == path)
    else {
        return;
    };
    let is_removable = state.worktrees.check_of(made) == Some(&WorktreeCheck::Removable)
        && !is_in_use(state, made);
    if is_removable {
        let path = made.folder.path().to_owned();
        state.worktrees.removed = None;
        state.worktrees.checks.insert(path, WorktreeCheck::Removing);
    }
}

pub(crate) fn report(state: &mut NotchState, report: WorktreeReport) {
    match report {
        WorktreeReport::Inspected { folder, inspection } => inspected(state, &folder, inspection),
        WorktreeReport::Made { folder, made } => made_for(state, &folder, made),
        WorktreeReport::Checked { folder, check } => {
            let is_awaited = state.worktrees.made_at(&folder).is_some()
                && matches!(
                    state.worktrees.checks.get(folder.path()),
                    Some(WorktreeCheck::Checking | WorktreeCheck::Removing)
                );
            if is_awaited {
                state
                    .worktrees
                    .checks
                    .insert(folder.path().to_owned(), check);
            }
        }
        WorktreeReport::Gone(folder) => forget(state, &folder),
        WorktreeReport::Removed {
            folder,
            is_branch_kept,
        } => {
            if let Some(made) = state.worktrees.made_at(&folder) {
                state.worktrees.removed = Some(RemovedWorktree {
                    name: made.name.clone(),
                    is_branch_kept,
                });
                forget(state, &folder);
            }
        }
    }
}

pub(crate) fn follow(state: &mut NotchState) {
    let is_open = state.new_session_form().is_some();
    let worktrees = &mut state.worktrees;
    if !is_open {
        worktrees.checks.clear();
        worktrees.removed = None;
        return;
    }
    let made: Vec<String> = worktrees
        .made
        .iter()
        .map(|made| made.folder.path().to_owned())
        .collect();
    worktrees.checks.retain(|path, _| made.contains(path));
    for path in made {
        worktrees
            .checks
            .entry(path)
            .or_insert(WorktreeCheck::Checking);
    }
}

pub(crate) fn is_in_use(state: &NotchState, made: &MadeWorktree) -> bool {
    state
        .acting
        .owned
        .iter()
        .any(|(session_identifier, folder)| {
            made.holds(folder) && state.session(session_identifier).is_some()
        })
}

fn inspected(state: &mut NotchState, folder: &Folder, inspection: FolderInspection) {
    let is_busy = state
        .acting
        .owned
        .iter()
        .any(|(session_identifier, owned)| {
            owned == folder && state.session(session_identifier).is_some()
        });
    let Some(PanelForm::NewSession(form)) = &mut state.panel else {
        return;
    };
    if form.folder.as_ref() != Some(folder) || form.inspection.is_some() {
        return;
    }
    if is_busy && matches!(inspection, FolderInspection::Offered(_)) {
        form.work_place = WorkPlace::NewWorktree;
    }
    form.inspection = Some(inspection);
}

fn made_for(state: &mut NotchState, folder: &Folder, made: Result<MadeWorktree, WorktreeFailure>) {
    let pending = match &mut state.panel {
        Some(PanelForm::NewSession(form))
            if form
                .making
                .as_ref()
                .is_some_and(|pending| &pending.order.folder == folder) =>
        {
            form.making.take()
        }
        _ => None,
    };
    match made {
        Ok(made) => {
            record(state, made.clone());
            if let Some(pending) = pending {
                let started = made
                    .within(&pending.within)
                    .ok_or(Refusal::UnusableFolder)
                    .and_then(|session_folder| {
                        acting::changes::start(
                            state,
                            pending.agent_identifier,
                            session_folder,
                            pending.approval,
                            pending.prompt,
                        )
                    });
                fresh::changes::follow_the_start(state, started);
            }
        }
        Err(failure) => {
            if let (Some(_), Some(PanelForm::NewSession(form))) = (pending, &mut state.panel) {
                form.worktree_failure = Some(failure);
            }
        }
    }
}

fn record(state: &mut NotchState, made: MadeWorktree) {
    let worktrees = &mut state.worktrees;
    worktrees.made.retain(|kept| kept.folder != made.folder);
    worktrees.made.insert(0, made);
    worktrees.made.truncate(MOST_MADE_WORKTREES);
}

fn forget(state: &mut NotchState, folder: &Folder) {
    state.worktrees.made.retain(|made| &made.folder != folder);
    state.worktrees.checks.remove(folder.path());
}
