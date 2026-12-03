use blossom_domain::request;

use super::marker::PlanItemMarker;
use super::span::{PlanSpan, spans_of};
use crate::request::content::change::count;

#[derive(uniffi::Enum)]
pub enum PlanBlockKind {
    Heading {
        level: u32,
        spans: Vec<PlanSpan>,
    },
    Paragraph {
        spans: Vec<PlanSpan>,
    },
    Item {
        depth: u32,
        marker: PlanItemMarker,
        spans: Vec<PlanSpan>,
    },
    Code {
        text: String,
    },
    Rule,
    Table {
        rows: Vec<Vec<Vec<PlanSpan>>>,
    },
}

impl From<request::BlockKind> for PlanBlockKind {
    fn from(kind: request::BlockKind) -> Self {
        match kind {
            request::BlockKind::Heading { level, spans } => Self::Heading {
                level: count(level),
                spans: spans_of(spans),
            },
            request::BlockKind::Paragraph(spans) => Self::Paragraph {
                spans: spans_of(spans),
            },
            request::BlockKind::Item {
                depth,
                marker,
                spans,
            } => Self::Item {
                depth: count(depth),
                marker: marker.into(),
                spans: spans_of(spans),
            },
            request::BlockKind::Code(text) => Self::Code { text },
            request::BlockKind::Rule => Self::Rule,
            request::BlockKind::Table(rows) => Self::Table {
                rows: rows
                    .into_iter()
                    .map(|row| row.into_iter().map(spans_of).collect())
                    .collect(),
            },
        }
    }
}
