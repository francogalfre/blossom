use super::{MadeWorktree, WorktreeCheck, WorktreeOrder};
use crate::acting::Folder;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeTask {
    Inspect(Folder),
    Make(WorktreeOrder),
    Check(MadeWorktree),
    Remove(MadeWorktree),
}

pub fn worktree_tasks(previous: &NotchState, current: &NotchState) -> Vec<WorktreeTask> {
    let inspection = awaited(current)
        .filter(|folder| awaited(previous) != Some(*folder))
        .map(|folder| WorktreeTask::Inspect(folder.clone()));
    let making = ordered(current)
        .filter(|order| ordered(previous) != Some(*order))
        .map(|order| WorktreeTask::Make(order.clone()));
    let checks = current.worktrees.made.iter().filter_map(|made| {
        let check = current.worktrees.check_of(made)?;
        if previous.worktrees.check_of(made) == Some(check) {
            return None;
        }
        match check {
            WorktreeCheck::Checking => Some(WorktreeTask::Check(made.clone())),
            WorktreeCheck::Removing => Some(WorktreeTask::Remove(made.clone())),
            WorktreeCheck::Removable | WorktreeCheck::Kept(_) | WorktreeCheck::Unreadable(_) => {
                None
            }
        }
    });
    inspection.into_iter().chain(making).chain(checks).collect()
}

fn awaited(state: &NotchState) -> Option<&Folder> {
    state
        .new_session_form()
        .filter(|form| form.inspection.is_none())
        .and_then(|form| form.folder.as_ref())
}

fn ordered(state: &NotchState) -> Option<&WorktreeOrder> {
    state
        .new_session_form()
        .and_then(|form| form.making.as_ref())
        .map(|pending| &pending.order)
}
