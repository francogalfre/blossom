use blossom_application::mode;

use super::WorktreeCheck;

#[derive(uniffi::Record)]
pub struct ShownMadeWorktree {
    pub path: String,
    pub name: String,
    pub branch: String,
    pub repository: String,
    pub check: WorktreeCheck,
    pub is_in_use: bool,
}

impl From<mode::ShownMadeWorktree> for ShownMadeWorktree {
    fn from(made: mode::ShownMadeWorktree) -> Self {
        Self {
            path: made.path,
            name: made.name,
            branch: made.branch,
            repository: made.repository,
            check: made.check.into(),
            is_in_use: made.is_in_use,
        }
    }
}
