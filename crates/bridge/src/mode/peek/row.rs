use blossom_application::mode;

use crate::ear::Badge;
use crate::mode::progress::SessionProgress;

#[derive(uniffi::Record)]
pub struct SessionRow {
    pub identifier: String,
    pub title: Option<String>,
    pub badge: Option<Badge>,
    pub reason: Option<String>,
    pub since_epoch_milliseconds: u64,
    pub progress: Option<SessionProgress>,
    pub is_selected: bool,
}

impl From<mode::SessionRow> for SessionRow {
    fn from(row: mode::SessionRow) -> Self {
        Self {
            identifier: row.identifier.0,
            title: row.title,
            badge: Badge::for_priority(row.priority),
            reason: row.reason,
            since_epoch_milliseconds: row.since.0,
            progress: row.progress.map(SessionProgress::from),
            is_selected: row.is_selected,
        }
    }
}
