use blossom_application::adapter;

#[derive(uniffi::Enum)]
pub enum StopReason {
    CommandNotFound,
    LaunchFailed,
    IncompatibleVersion,
    InvalidManifest,
    Exited,
}

impl From<adapter::StopReason> for StopReason {
    fn from(reason: adapter::StopReason) -> Self {
        match reason {
            adapter::StopReason::CommandNotFound => Self::CommandNotFound,
            adapter::StopReason::LaunchFailed => Self::LaunchFailed,
            adapter::StopReason::IncompatibleVersion => Self::IncompatibleVersion,
            adapter::StopReason::InvalidManifest => Self::InvalidManifest,
            adapter::StopReason::Exited => Self::Exited,
        }
    }
}
