#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    CommandNotFound,
    PackageNotFound,
    LaunchFailed,
    IncompatibleVersion,
    InvalidManifest,
    TooManyAgents,
    ManifestOverdue,
    Exited,
    TooManySessions,
    TooManyRequests,
    StoppedReading,
    Revoked,
}

impl StopReason {
    pub fn leaves_a_process(self) -> bool {
        matches!(
            self,
            Self::TooManySessions | Self::TooManyRequests | Self::Revoked
        )
    }
}
