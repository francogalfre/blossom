use crate::priority::Priority;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Working,
    Waiting,
    Completed,
    Failed,
}

impl SessionStatus {
    pub fn is_finished(self) -> bool {
        matches!(self, Self::Completed | Self::Failed)
    }

    pub fn priority(self) -> Priority {
        match self {
            Self::Working => Priority::Routine,
            Self::Waiting => Priority::NeedsYou,
            Self::Completed => Priority::Done,
            Self::Failed => Priority::Failed,
        }
    }
}
