use blossom_domain::priority::Priority;
use blossom_domain::session::SessionStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Done,
    Failed,
    NeedsYou,
}

impl ToastKind {
    pub fn of_status(status: SessionStatus) -> Option<Self> {
        match status {
            SessionStatus::Working => None,
            SessionStatus::Waiting => Some(Self::NeedsYou),
            SessionStatus::Completed => Some(Self::Done),
            SessionStatus::Failed => Some(Self::Failed),
        }
    }

    pub fn priority(self) -> Priority {
        match self {
            Self::Done => Priority::Done,
            Self::Failed => Priority::Failed,
            Self::NeedsYou => Priority::NeedsYou,
        }
    }
}
