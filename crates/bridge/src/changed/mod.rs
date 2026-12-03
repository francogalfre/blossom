mod file;
mod kind;

pub use file::ChangedFile;
pub use kind::ChangeKind;

use blossom_domain::session;

#[derive(uniffi::Record)]
pub struct SessionChanges {
    pub files: Vec<ChangedFile>,
    pub unlisted: u32,
    pub file_count: u32,
    pub added: u32,
    pub removed: u32,
    pub commits: u32,
}

impl From<session::Changes> for SessionChanges {
    fn from(changes: session::Changes) -> Self {
        Self {
            files: changes
                .files()
                .iter()
                .cloned()
                .map(ChangedFile::from)
                .collect(),
            unlisted: changes.unlisted(),
            file_count: changes.file_count(),
            added: changes.added(),
            removed: changes.removed(),
            commits: changes.commits().unwrap_or(0),
        }
    }
}
