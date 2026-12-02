use blossom_ledger::Span;
use blossom_plugin::{Block, Meter, Row};

use crate::window::{Window, moment};

pub(crate) struct Limits {
    pub(crate) seconds: i64,
    pub(crate) windows: Vec<Window>,
}

impl Limits {
    pub(crate) fn most_used(&self, now: i64) -> Option<String> {
        self.windows
            .iter()
            .filter(|window| window.resets_at.is_some_and(|resets_at| resets_at > now))
            .filter_map(|window| Some((window.percent()?, window)))
            .max_by_key(|(percent, _)| *percent)
            .map(|(percent, window)| format!("{percent}% of {}", window.name()))
    }

    pub(crate) fn blocks(&self, span: Span, now: i64) -> Vec<Block> {
        let meters: Vec<Meter> = self
            .windows
            .iter()
            .filter_map(|window| window.meter(span, now))
            .collect();
        if meters.is_empty() {
            return Vec::new();
        }
        vec![
            Block::Rows {
                rows: vec![Row {
                    title: "Limits of the plan".to_owned(),
                    subtitle: Some(format!(
                        "As Codex last read them, at {}",
                        moment(span, self.seconds)
                    )),
                    value: None,
                    status: None,
                }],
            },
            Block::Meters { meters },
        ]
    }
}
