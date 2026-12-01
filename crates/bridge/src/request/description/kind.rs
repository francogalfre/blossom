use blossom_domain::request;

#[derive(uniffi::Enum)]
pub enum PartKind {
    Plain,
    Escaped,
    Marked,
}

impl From<request::PartKind> for PartKind {
    fn from(kind: request::PartKind) -> Self {
        match kind {
            request::PartKind::Plain => Self::Plain,
            request::PartKind::Escaped => Self::Escaped,
            request::PartKind::Marked => Self::Marked,
        }
    }
}
