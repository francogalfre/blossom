#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    CommandNotFound,
    LaunchFailed,
    IncompatibleVersion,
    InvalidManifest,
    ManifestOverdue,
    Exited,
}
