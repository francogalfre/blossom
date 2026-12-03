use super::{ItemMarker, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    Heading {
        level: usize,
        spans: Vec<Span>,
    },
    Paragraph(Vec<Span>),
    Item {
        depth: usize,
        marker: ItemMarker,
        spans: Vec<Span>,
    },
    Code(String),
    Rule,
    Table(Vec<Vec<Vec<Span>>>),
}
