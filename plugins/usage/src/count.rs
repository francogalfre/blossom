use std::collections::BTreeMap;

use blossom_ledger::{
    Lines, Log, Reader, Response, SHORTEST_STAMP, Tally, Tokens, seconds, stamped,
};

use crate::record::Record;

const USAGE_FIELD: &str = "\"usage\"";
const SHORTEST_RECORD: usize = USAGE_FIELD.len() + SHORTEST_STAMP;

pub(crate) struct Count {
    tally: Tally,
    folder: String,
    responses: BTreeMap<(String, String), Tokens>,
}

impl Count {
    pub(crate) fn of(logs: &[&Log], mut tally: Tally) -> Tally {
        let mut reader = Reader::new(&tally);
        let mut count = Self {
            tally,
            folder: String::new(),
            responses: BTreeMap::new(),
        };
        for log in logs {
            count.folder.clone_from(&log.folder);
            reader.read(log, &mut count);
        }
        tally = count.tally;
        reader.mark(&mut tally);
        tally
    }

    fn add(&mut self, line: &str) {
        let span = self.tally.span();
        if !line.contains(USAGE_FIELD) || !stamped(line).is_some_and(|time| span.holds(time)) {
            return;
        }
        let Ok(record) = serde_json::from_str::<Record>(line) else {
            return;
        };
        let Some(time) = record.timestamp().and_then(seconds) else {
            return;
        };
        let Some(tokens) = record.tokens() else {
            return;
        };
        let (tokens, largest) = match record.key() {
            Some(key) => self.grown(key, tokens),
            None => (tokens, tokens),
        };
        let project = record
            .project()
            .or_else(|| self.folder.rsplit('-').find(|part| !part.is_empty()))
            .unwrap_or(&self.folder)
            .to_owned();
        self.tally.add(Response {
            seconds: time,
            project: &project,
            model: record.model(),
            tokens,
            prompt: largest.prompt(),
        });
    }

    fn grown(&mut self, response: (String, String), tokens: Tokens) -> (Tokens, Tokens) {
        let counted = self.responses.entry(response).or_default();
        let largest = counted.largest(tokens);
        let grown = largest.beyond(*counted);
        *counted = largest;
        (grown, largest)
    }
}

impl Lines for Count {
    fn shortest(&self) -> usize {
        SHORTEST_RECORD
    }

    fn line(&mut self, _: usize, line: &str) {
        self.add(line);
    }
}
