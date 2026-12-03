use blossom_application::worktree;

#[derive(uniffi::Enum)]
pub enum GitFault {
    Missing,
    Slow,
    Failed { said: String },
}

impl From<worktree::GitFault> for GitFault {
    fn from(fault: worktree::GitFault) -> Self {
        match fault {
            worktree::GitFault::Missing => Self::Missing,
            worktree::GitFault::Slow => Self::Slow,
            worktree::GitFault::Failed(said) => Self::Failed { said },
        }
    }
}
