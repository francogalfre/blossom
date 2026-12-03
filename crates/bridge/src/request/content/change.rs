use blossom_domain::request;

use super::line::ChangedLine;

#[derive(uniffi::Record)]
pub struct FileChange {
    pub file_name: String,
    pub is_new: bool,
    pub added_count: u32,
    pub removed_count: u32,
    pub lines: Vec<ChangedLine>,
}

impl From<request::FileChange> for FileChange {
    fn from(change: request::FileChange) -> Self {
        let difference = change.difference();
        Self {
            is_new: change.before.is_none(),
            file_name: change.file_name,
            added_count: count(difference.added_count),
            removed_count: count(difference.removed_count),
            lines: difference
                .lines
                .into_iter()
                .map(ChangedLine::from)
                .collect(),
        }
    }
}

pub(super) fn count(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}
