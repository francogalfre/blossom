use std::path::Path;

use blossom_domain::session::{ChangeKind, ChangedFile, Changes};
use blossom_protocol::changes::{ChangesResult, FileChange};

use super::line::one_line;

const LONGEST_FILE_NAME: usize = 120;

pub(super) fn changes_of(result: ChangesResult) -> Option<Changes> {
    let changes = result.changes?;
    let read = changes.files.len();
    let files: Vec<ChangedFile> = changes
        .files
        .into_iter()
        .filter_map(|file| {
            let name = one_line(
                Path::new(&file.name).file_name()?.to_str()?,
                LONGEST_FILE_NAME,
            )?;
            let kind = match file.change {
                FileChange::Modified => ChangeKind::Modified,
                FileChange::Added => ChangeKind::Added,
                FileChange::Deleted => ChangeKind::Deleted,
            };
            Some(ChangedFile::new(name, kind, file.added.zip(file.removed)))
        })
        .collect();
    let unnamed = (read - files.len()) as u64;
    Some(Changes::new(
        files,
        changes.unlisted.saturating_add(unnamed),
        changes.added,
        changes.removed,
        changes.commits,
    ))
}

#[cfg(test)]
mod tests {
    use blossom_protocol::changes::{ChangedFile as WireFile, SessionChanges};

    use super::*;

    #[test]
    fn each_file_is_named_without_its_folder_on_one_line_and_cut() {
        let changes = changes_of(result(vec![
            wire(
                "crates/reducer.rs",
                FileChange::Modified,
                Some(48),
                Some(12),
            ),
            wire("line\nbreak\u{202e}.rs", FileChange::Added, None, None),
            wire(&"a".repeat(300), FileChange::Deleted, Some(0), Some(3)),
            wire("/", FileChange::Modified, Some(1), Some(1)),
            wire("   ", FileChange::Modified, Some(1), Some(1)),
            wire("half.rs", FileChange::Modified, Some(1), None),
        ]))
        .expect("a reading");

        let names: Vec<&str> = changes
            .files()
            .iter()
            .map(|file| file.name.as_str())
            .collect();
        assert_eq!(names[0], "reducer.rs");
        assert_eq!(names[1], "line break.rs");
        assert_eq!(names[2].chars().count(), LONGEST_FILE_NAME);
        assert!(names[2].ends_with('…'));
        assert_eq!(names[3], "half.rs");
        assert_eq!(changes.files()[0].lines, Some((48, 12)));
        assert_eq!(changes.files()[1].kind, ChangeKind::Added);
        assert_eq!(changes.files()[3].lines, None);
        assert_eq!(changes.unlisted(), 4);
        assert_eq!(changes.commits(), Some(1));
    }

    #[test]
    fn no_reading_is_no_changes() {
        assert_eq!(changes_of(ChangesResult { changes: None }), None);
    }

    fn result(files: Vec<WireFile>) -> ChangesResult {
        ChangesResult {
            changes: Some(SessionChanges {
                files,
                unlisted: 2,
                added: 50,
                removed: 16,
                commits: Some(1),
            }),
        }
    }

    fn wire(name: &str, change: FileChange, added: Option<u64>, removed: Option<u64>) -> WireFile {
        WireFile {
            name: name.to_owned(),
            change,
            added,
            removed,
        }
    }
}
