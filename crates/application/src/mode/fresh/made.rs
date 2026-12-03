use crate::state::NotchState;
use crate::worktree::{MadeWorktree, WorktreeCheck, changes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownMadeWorktree {
    pub path: String,
    pub name: String,
    pub branch: String,
    pub repository: String,
    pub check: WorktreeCheck,
    pub is_in_use: bool,
}

impl ShownMadeWorktree {
    pub fn project(state: &NotchState, made: &MadeWorktree) -> Self {
        let repository = made.repository.path().trim_end_matches('/');
        Self {
            path: made.folder.path().to_owned(),
            name: made.name.text().to_owned(),
            branch: made.name.branch(),
            repository: repository
                .rsplit('/')
                .next()
                .unwrap_or(repository)
                .to_owned(),
            check: state
                .worktrees
                .check_of(made)
                .cloned()
                .unwrap_or(WorktreeCheck::Checking),
            is_in_use: changes::is_in_use(state, made),
        }
    }
}
