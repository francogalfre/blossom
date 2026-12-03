use blossom_domain::session;

use super::ChangeKind;

#[derive(uniffi::Record)]
pub struct ChangedFile {
    pub name: String,
    pub kind: ChangeKind,
    pub added: Option<u32>,
    pub removed: Option<u32>,
}

impl From<session::ChangedFile> for ChangedFile {
    fn from(file: session::ChangedFile) -> Self {
        Self {
            name: file.name,
            kind: file.kind.into(),
            added: file.lines.map(|(added, _)| added),
            removed: file.lines.map(|(_, removed)| removed),
        }
    }
}
