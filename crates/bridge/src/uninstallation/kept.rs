use blossom_infrastructure::uninstallation;

#[derive(uniffi::Record)]
pub struct KeptEntry {
    pub path: String,
    pub reason: KeptReason,
}

#[derive(uniffi::Enum)]
pub enum KeptReason {
    Backups,
    Shared,
    Link,
}

impl From<&uninstallation::KeptEntry> for KeptEntry {
    fn from(entry: &uninstallation::KeptEntry) -> Self {
        Self {
            path: entry.path.display().to_string(),
            reason: match entry.reason {
                uninstallation::KeptReason::Backups => KeptReason::Backups,
                uninstallation::KeptReason::Shared => KeptReason::Shared,
                uninstallation::KeptReason::Link => KeptReason::Link,
            },
        }
    }
}
