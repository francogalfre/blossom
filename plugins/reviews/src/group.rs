use std::cmp::Reverse;

use crate::answer::Search;
use crate::pull::Pull;

pub(crate) struct Group {
    pub(crate) pulls: Vec<Pull>,
    pub(crate) total: u64,
}

impl Group {
    pub(crate) fn of(search: Search) -> Self {
        let mut pulls: Vec<Pull> = search
            .nodes
            .into_iter()
            .flatten()
            .filter_map(Pull::of)
            .collect();
        pulls.sort_by_key(|pull| Reverse(pull.updated_seconds));
        let total = search.issue_count.max(pulls.len() as u64);
        Self { pulls, total }
    }

    pub(crate) fn has_more_than(&self, shown: usize) -> bool {
        self.total > shown.min(self.pulls.len()) as u64
    }
}
