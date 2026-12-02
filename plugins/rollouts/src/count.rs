use std::cmp::Reverse;
use std::collections::BTreeSet;

use blossom_ledger::{Lines, Log, Reader, Response, SHORTEST_STAMP, Tally};

use crate::entry::Entry;
use crate::limits::Limits;

const SHORTEST_ENTRY: usize = SHORTEST_STAMP + "\"turn_context\"".len();
const ROLLOUT_PREFIX: &str = "rollout-";
const ROLLOUT_EXTENSION: &str = ".jsonl";
const ROLLOUT_STAMP_LENGTH: usize = "2026-12-01T09-00-00-".len();
const ROLLOUT_SEPARATOR: char = '_';

pub(crate) struct Count {
    tally: Tally,
    limits: Option<Limits>,
    responses: BTreeSet<String>,
    totals: BTreeSet<[u64; 12]>,
    thread: Option<String>,
    entries: Vec<(usize, i64, Entry)>,
}

struct Context {
    project: String,
    model: Option<String>,
}

impl Count {
    pub(crate) fn of(logs: &[&Log], tally: Tally) -> (Tally, Option<Limits>) {
        let mut reader = Reader::new(&tally);
        let mut count = Self {
            tally,
            limits: None,
            responses: BTreeSet::new(),
            totals: BTreeSet::new(),
            thread: None,
            entries: Vec::new(),
        };
        for log in logs {
            count.thread = thread(log.name());
            reader.read(log, &mut count);
            count.settle();
        }
        let mut tally = count.tally;
        reader.mark(&mut tally);
        (tally, count.limits)
    }

    fn settle(&mut self) {
        let mut entries = std::mem::take(&mut self.entries);
        entries.sort_by_key(|(window, _, _)| Reverse(*window));
        let has_records = entries
            .iter()
            .any(|(_, _, entry)| matches!(entry, Entry::Record { .. }));
        let mut context = Context {
            project: String::new(),
            model: None,
        };
        for (_, seconds, entry) in entries {
            match entry {
                Entry::Context { project, model } => {
                    context = Context {
                        project: project.unwrap_or_default(),
                        model,
                    };
                }
                Entry::Record {
                    thread,
                    response,
                    model,
                    tokens,
                } => {
                    let is_copied =
                        matches!((&thread, &self.thread), (Some(own), Some(file)) if own != file);
                    let is_new = response.is_none_or(|response| self.responses.insert(response));
                    if !is_copied && is_new {
                        self.tally.add(Response {
                            seconds,
                            project: &context.project,
                            model: model.as_deref().or(context.model.as_deref()),
                            tokens,
                            prompt: tokens.prompt(),
                        });
                    }
                }
                Entry::Count {
                    totals,
                    tokens,
                    limits,
                } => {
                    if let Some(limits) = limits
                        && self
                            .limits
                            .as_ref()
                            .is_none_or(|newest| newest.seconds <= limits.seconds)
                    {
                        self.limits = Some(limits);
                    }
                    if let (false, Some(totals), Some(tokens)) = (has_records, totals, tokens)
                        && self.totals.insert(totals)
                    {
                        self.tally.add(Response {
                            seconds,
                            project: &context.project,
                            model: context.model.as_deref(),
                            tokens,
                            prompt: tokens.prompt(),
                        });
                    }
                }
            }
        }
    }
}

impl Lines for Count {
    fn shortest(&self) -> usize {
        SHORTEST_ENTRY
    }

    fn line(&mut self, window: usize, line: &str) {
        if let Some((seconds, entry)) = Entry::read(line) {
            self.entries.push((window, seconds, entry));
        }
    }
}

fn thread(name: &str) -> Option<String> {
    let stamped = name
        .strip_prefix(ROLLOUT_PREFIX)?
        .strip_suffix(ROLLOUT_EXTENSION)?;
    let identifier = stamped.get(ROLLOUT_STAMP_LENGTH..)?;
    identifier
        .split(ROLLOUT_SEPARATOR)
        .next()
        .filter(|identifier| !identifier.is_empty())
        .map(str::to_owned)
}
