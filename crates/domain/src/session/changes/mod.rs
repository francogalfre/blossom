mod file;
mod kind;

pub use file::ChangedFile;
pub use kind::ChangeKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    files: Vec<ChangedFile>,
    unlisted: u32,
    added: u32,
    removed: u32,
    commits: Option<u32>,
}

impl Changes {
    pub const MOST_LISTED_FILES: usize = 50;

    pub fn new(
        mut files: Vec<ChangedFile>,
        unlisted: u64,
        added: u64,
        removed: u64,
        commits: Option<u64>,
    ) -> Self {
        let cut = files.len().saturating_sub(Self::MOST_LISTED_FILES);
        files.truncate(Self::MOST_LISTED_FILES);
        Self {
            files,
            unlisted: within_a_count(unlisted.saturating_add(cut as u64)),
            added: within_a_count(added),
            removed: within_a_count(removed),
            commits: commits.map(within_a_count),
        }
    }

    pub fn files(&self) -> &[ChangedFile] {
        &self.files
    }

    pub fn unlisted(&self) -> u32 {
        self.unlisted
    }

    pub fn added(&self) -> u32 {
        self.added
    }

    pub fn removed(&self) -> u32 {
        self.removed
    }

    pub fn commits(&self) -> Option<u32> {
        self.commits
    }

    pub fn file_count(&self) -> u32 {
        within_a_count(self.files.len() as u64).saturating_add(self.unlisted)
    }

    pub fn is_uncommitted(&self) -> bool {
        self.file_count() > 0
    }

    pub fn is_empty(&self) -> bool {
        !self.is_uncommitted() && self.commits.unwrap_or(0) == 0
    }
}

fn within_a_count(count: u64) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_fifty_files_the_rest_are_counted_and_not_listed() {
        let files = (0..200)
            .map(|index| ChangedFile::new(format!("file{index}.rs"), ChangeKind::Added, None))
            .collect();

        let changes = Changes::new(files, 3, 200, 0, None);

        assert_eq!(changes.files().len(), 50);
        assert_eq!(changes.unlisted(), 153);
        assert_eq!(changes.file_count(), 203);
        assert!(changes.is_uncommitted());
    }

    #[test]
    fn counts_past_the_range_of_a_count_stay_at_its_end() {
        let changes = Changes::new(Vec::new(), u64::MAX, u64::MAX, 7, Some(u64::MAX));

        assert_eq!(changes.unlisted(), u32::MAX);
        assert_eq!(changes.added(), u32::MAX);
        assert_eq!(changes.removed(), 7);
        assert_eq!(changes.commits(), Some(u32::MAX));
    }

    #[test]
    fn a_clean_tree_without_commits_has_nothing_to_say() {
        assert!(Changes::new(Vec::new(), 0, 0, 0, None).is_empty());
        assert!(Changes::new(Vec::new(), 0, 0, 0, Some(0)).is_empty());
        let committed = Changes::new(Vec::new(), 0, 0, 0, Some(2));
        assert!(!committed.is_empty());
        assert!(!committed.is_uncommitted());
    }
}
