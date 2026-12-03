use blossom_application::worktree;

#[derive(uniffi::Enum)]
pub enum Keeping {
    Changes,
    Stash,
    Commits { count: u32 },
    Locked,
    Submodules,
}

impl From<worktree::Keeping> for Keeping {
    fn from(keeping: worktree::Keeping) -> Self {
        match keeping {
            worktree::Keeping::Changes => Self::Changes,
            worktree::Keeping::Stash => Self::Stash,
            worktree::Keeping::Commits(count) => Self::Commits { count },
            worktree::Keeping::Locked => Self::Locked,
            worktree::Keeping::Submodules => Self::Submodules,
        }
    }
}
