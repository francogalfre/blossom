use std::collections::BTreeSet;

use super::credentials::CREDENTIALS;
use super::scope::{related, within};

pub(super) struct Reach {
    pub(super) asked: Vec<String>,
    pub(super) unasked: BTreeSet<String>,
    pub(super) hidden: BTreeSet<String>,
}

impl Reach {
    pub(super) fn new(
        asked: &BTreeSet<String>,
        found: &BTreeSet<String>,
        hidden: &BTreeSet<String>,
    ) -> Self {
        Self {
            asked: asked.iter().cloned().collect(),
            unasked: found
                .iter()
                .filter(|path| !asked.iter().any(|asked| related(path, asked)))
                .cloned()
                .collect(),
            hidden: hidden.clone(),
        }
    }

    pub(super) fn secrets(&self) -> Vec<String> {
        let written: BTreeSet<String> = CREDENTIALS
            .iter()
            .map(|(_, file)| (*file).to_owned())
            .chain(self.unasked.iter().cloned())
            .filter(|path| !self.asked.iter().any(|asked| related(path, asked)))
            .collect();
        written
            .iter()
            .filter(|path| {
                !written
                    .iter()
                    .any(|other| other != *path && within(other, path))
            })
            .cloned()
            .collect()
    }

    pub(super) fn is_asked(&self, path: &str) -> bool {
        self.asked.iter().any(|asked| within(path, asked))
    }
}
