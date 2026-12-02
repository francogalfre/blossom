use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptEntry {
    pub path: PathBuf,
    pub reason: KeptReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptReason {
    Backups,
    Shared,
    Link,
}
