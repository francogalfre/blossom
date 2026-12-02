use blossom_plugin::StageStatus;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    Queued,
    Building,
    Ready,
    Error,
    Canceled,
    Blocked,
    Deleted,
    Unknown,
}

impl State {
    pub(crate) fn of(ready_state: &str) -> Self {
        match ready_state {
            "QUEUED" => Self::Queued,
            "INITIALIZING" | "BUILDING" => Self::Building,
            "READY" => Self::Ready,
            "ERROR" => Self::Error,
            "CANCELED" => Self::Canceled,
            "BLOCKED" => Self::Blocked,
            "DELETED" => Self::Deleted,
            _ => Self::Unknown,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Building => "Building",
            Self::Ready => "Ready",
            Self::Error => "Error",
            Self::Canceled => "Canceled",
            Self::Blocked => "Blocked",
            Self::Deleted => "Deleted",
            Self::Unknown => "Unknown state",
        }
    }

    pub(crate) fn status(self) -> Option<StageStatus> {
        match self {
            Self::Queued => Some(StageStatus::Pending),
            Self::Building => Some(StageStatus::InProgress),
            Self::Ready => Some(StageStatus::Completed),
            Self::Error => Some(StageStatus::Failed),
            Self::Canceled | Self::Blocked | Self::Deleted => Some(StageStatus::Skipped),
            Self::Unknown => None,
        }
    }
}
