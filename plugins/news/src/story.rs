use blossom_plugin::{MAXIMUM_TEXT_LENGTH, text};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Story {
    title: Option<String>,
    score: Option<u64>,
    #[serde(default)]
    dead: bool,
    #[serde(default)]
    deleted: bool,
}

impl Story {
    pub(crate) fn made_plain(self) -> Self {
        Self {
            title: self
                .title()
                .and_then(|title| text::line(title, MAXIMUM_TEXT_LENGTH)),
            score: self.score,
            dead: false,
            deleted: false,
        }
    }

    pub(crate) fn title(&self) -> Option<&str> {
        self.title
            .as_deref()
            .filter(|_| !self.dead && !self.deleted)
    }

    pub(crate) fn score(&self) -> Option<u64> {
        self.score
    }
}
