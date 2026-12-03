use blossom_application::state::ToastKind;
use blossom_domain::priority::Priority;

#[derive(uniffi::Enum)]
pub enum Badge {
    NeedsYou,
    Failed,
    Done,
}

impl Badge {
    pub fn for_priority(priority: Priority) -> Option<Self> {
        match priority {
            Priority::Routine => None,
            Priority::Done => Some(Self::Done),
            Priority::Failed => Some(Self::Failed),
            Priority::NeedsYou => Some(Self::NeedsYou),
        }
    }
}

impl From<ToastKind> for Badge {
    fn from(kind: ToastKind) -> Self {
        match kind {
            ToastKind::NeedsYou | ToastKind::Limit => Self::NeedsYou,
            ToastKind::Failed => Self::Failed,
            ToastKind::Done | ToastKind::Alert | ToastKind::Automation => Self::Done,
        }
    }
}
