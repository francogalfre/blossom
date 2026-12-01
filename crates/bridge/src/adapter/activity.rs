use blossom_application::adapter;

use super::reason::StopReason;

#[derive(uniffi::Enum)]
pub enum AdapterActivity {
    Off,
    Starting,
    Idle,
    Active { session_count: u32 },
    Stopped { reason: StopReason },
}

impl From<adapter::AdapterActivity> for AdapterActivity {
    fn from(activity: adapter::AdapterActivity) -> Self {
        match activity {
            adapter::AdapterActivity::Off => Self::Off,
            adapter::AdapterActivity::Starting => Self::Starting,
            adapter::AdapterActivity::Idle => Self::Idle,
            adapter::AdapterActivity::Active { session_count } => Self::Active {
                session_count: u32::try_from(session_count).unwrap_or(u32::MAX),
            },
            adapter::AdapterActivity::Stopped(reason) => Self::Stopped {
                reason: reason.into(),
            },
        }
    }
}
