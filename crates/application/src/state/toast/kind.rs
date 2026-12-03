use std::time::Duration;

use blossom_domain::priority::Priority;
use blossom_domain::session::SessionStatus;

const DONE_HOLD: Duration = Duration::from_secs(2);
const NEEDS_YOU_HOLD: Duration = Duration::from_secs(2);
const FAILED_HOLD: Duration = Duration::from_secs(2);
const ALERT_HOLD: Duration = Duration::from_secs(4);
const LIMIT_HOLD: Duration = Duration::from_secs(4);
const AUTOMATION_HOLD: Duration = Duration::from_secs(6);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Done,
    Failed,
    NeedsYou,
    Alert,
    Limit,
    Automation,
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

    pub fn is_passing(self) -> bool {
        matches!(
            self,
            Self::Done | Self::Alert | Self::Limit | Self::Automation
        )
    }

    pub fn raises_a_cue(self) -> bool {
        self != Self::Automation
    }

    pub fn priority(self) -> Priority {
        match self {
            Self::Done | Self::Alert | Self::Limit | Self::Automation => Priority::Done,
            Self::Failed => Priority::Failed,
            Self::NeedsYou => Priority::NeedsYou,
        }
    }

    pub fn hold(self) -> Duration {
        match self {
            Self::Done => DONE_HOLD,
            Self::Failed => FAILED_HOLD,
            Self::NeedsYou => NEEDS_YOU_HOLD,
            Self::Alert => ALERT_HOLD,
            Self::Limit => LIMIT_HOLD,
            Self::Automation => AUTOMATION_HOLD,
        }
    }
}
