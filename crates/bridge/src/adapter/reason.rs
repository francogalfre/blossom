use blossom_application::adapter;

#[derive(uniffi::Enum)]
pub enum StopReason {
    CommandNotFound,
    LaunchFailed,
    IncompatibleVersion,
    InvalidManifest,
    TooManyAgents,
    ManifestOverdue,
    Exited,
    TooManySessions,
    TooManyRequests,
    StoppedReading,
    PackageNotFound,
    Revoked,
}

impl From<adapter::StopReason> for StopReason {
    fn from(reason: adapter::StopReason) -> Self {
        match reason {
            adapter::StopReason::CommandNotFound => Self::CommandNotFound,
            adapter::StopReason::LaunchFailed => Self::LaunchFailed,
            adapter::StopReason::IncompatibleVersion => Self::IncompatibleVersion,
            adapter::StopReason::InvalidManifest => Self::InvalidManifest,
            adapter::StopReason::TooManyAgents => Self::TooManyAgents,
            adapter::StopReason::ManifestOverdue => Self::ManifestOverdue,
            adapter::StopReason::Exited => Self::Exited,
            adapter::StopReason::TooManySessions => Self::TooManySessions,
            adapter::StopReason::TooManyRequests => Self::TooManyRequests,
            adapter::StopReason::StoppedReading => Self::StoppedReading,
            adapter::StopReason::PackageNotFound => Self::PackageNotFound,
            adapter::StopReason::Revoked => Self::Revoked,
        }
    }
}
