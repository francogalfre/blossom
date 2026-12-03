use blossom_domain::request;

use super::change::count;

#[derive(uniffi::Enum)]
pub enum ChangedLine {
    Kept { text: String },
    Added { text: String },
    Removed { text: String },
    Folded { count: u32 },
}

impl From<request::ChangedLine> for ChangedLine {
    fn from(line: request::ChangedLine) -> Self {
        match line {
            request::ChangedLine::Kept(text) => Self::Kept { text },
            request::ChangedLine::Added(text) => Self::Added { text },
            request::ChangedLine::Removed(text) => Self::Removed { text },
            request::ChangedLine::Folded(folded) => Self::Folded {
                count: count(folded),
            },
        }
    }
}
