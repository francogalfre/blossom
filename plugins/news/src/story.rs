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
    pub(crate) fn title(&self) -> Option<&str> {
        self.title
            .as_deref()
            .filter(|_| !self.dead && !self.deleted)
    }

    pub(crate) fn score(&self) -> Option<u64> {
        self.score
    }
}
