use super::MadeWorktree;

pub(crate) const MOST_MADE_WORKTREES: usize = 16;
pub(crate) const MOST_NAME_CHARACTERS: usize = 40;
pub(crate) const MOST_NAME_WORDS: usize = 5;
pub const MOST_NUMBERED_NAMES: u32 = 9;

pub fn kept(worktrees: Vec<MadeWorktree>) -> Vec<MadeWorktree> {
    worktrees.into_iter().take(MOST_MADE_WORKTREES).collect()
}
