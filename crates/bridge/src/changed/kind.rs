use blossom_domain::session;

#[derive(uniffi::Enum)]
pub enum ChangeKind {
    Modified,
    Added,
    Deleted,
}

impl From<session::ChangeKind> for ChangeKind {
    fn from(kind: session::ChangeKind) -> Self {
        match kind {
            session::ChangeKind::Modified => Self::Modified,
            session::ChangeKind::Added => Self::Added,
            session::ChangeKind::Deleted => Self::Deleted,
        }
    }
}
