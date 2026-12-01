use blossom_domain::session::SessionStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
}
