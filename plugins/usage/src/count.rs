use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use blossom_plugin::files;

use crate::day::Day;
use crate::logs::Log;
use crate::record::Record;
use crate::tokens::Tokens;

const WINDOW: u64 = 1024 * 1024;
const MAXIMUM_BYTES: u64 = 8 * 1024 * 1024;
const MAXIMUM_READS: usize = 400;
const MAXIMUM_LINES: usize = 100_000;
const USAGE_FIELD: &str = "\"usage\"";
const TIMESTAMP_FIELD: &str = "\"timestamp\":\"";
const DATE_LENGTH: usize = 10;
const DATE_SEPARATORS: [usize; 2] = [4, 7];
const SHORTEST_RECORD: usize = USAGE_FIELD.len() + TIMESTAMP_FIELD.len() + DATE_LENGTH;

#[derive(Default)]
pub(crate) struct Count {
    pub(crate) total: Tokens,
    pub(crate) projects: BTreeMap<String, u64>,
    pub(crate) is_partial: bool,
    seen: BTreeSet<(String, String)>,
    bytes_read: u64,
    reads: usize,
    lines: usize,
}

impl Count {
    pub(crate) fn of(logs: &[Log], day: Day) -> Self {
        let prefix = day.prefix();
        let mut written_that_day: Vec<&Log> = logs
            .iter()
            .filter(|log| log.modified_seconds >= day.start_seconds())
            .collect();
        written_that_day.sort_by_key(|log| Reverse(log.modified_seconds));
        let mut count = Self::default();
        for log in written_that_day {
            count.read(log, &prefix);
        }
        count
    }

    fn read(&mut self, log: &Log, day: &str) {
        let mut end = log.size;
        let mut carried = String::new();
        loop {
            let from = end.saturating_sub(WINDOW);
            let read = WINDOW.min(log.size - from);
            if self.reads == MAXIMUM_READS || self.bytes_read + read > MAXIMUM_BYTES {
                self.is_partial = true;
                return;
            }
            self.reads += 1;
            self.bytes_read += read;
            let Ok(mut text) = files::read_window(&log.path, from) else {
                self.is_partial = true;
                return;
            };
            text.truncate(boundary(&text, (end - from) as usize));
            text.push_str(&carried);
            let first_whole_line = match from {
                0 => 0,
                _ => text.find('\n').map_or(text.len(), |index| index + 1),
            };
            let mut reached_an_earlier_day = false;
            for line in text[first_whole_line..]
                .lines()
                .filter(|line| line.len() >= SHORTEST_RECORD)
            {
                if self.lines == MAXIMUM_LINES {
                    self.is_partial = true;
                    return;
                }
                self.lines += 1;
                reached_an_earlier_day |= date(line).is_some_and(|date| date < day);
                self.add(line, day, &log.folder);
            }
            if from == 0 || reached_an_earlier_day {
                return;
            }
            carried = match first_whole_line as u64 > WINDOW {
                true => String::new(),
                false => text[..first_whole_line].to_owned(),
            };
            end = from;
        }
    }

    fn add(&mut self, line: &str, day: &str, folder: &str) {
        if !line.contains(USAGE_FIELD) || !line.contains(day) {
            return;
        }
        let Ok(record) = serde_json::from_str::<Record>(line) else {
            return;
        };
        let Some(tokens) = record.tokens().filter(|_| record.is_of(day)) else {
            return;
        };
        if let Some(key) = record.key()
            && !self.seen.insert(key)
        {
            return;
        }
        self.total.add(tokens);
        let project = record
            .project()
            .or_else(|| folder.rsplit('-').find(|part| !part.is_empty()))
            .unwrap_or(folder)
            .to_owned();
        let used = self.projects.entry(project).or_default();
        *used = used.saturating_add(tokens.total());
    }
}

fn date(line: &str) -> Option<&str> {
    let start = line.rfind(TIMESTAMP_FIELD)? + TIMESTAMP_FIELD.len();
    let date = line.get(start..start + DATE_LENGTH)?;
    let is_a_date = date.bytes().enumerate().all(|(index, byte)| match index {
        index if DATE_SEPARATORS.contains(&index) => byte == b'-',
        _ => byte.is_ascii_digit(),
    });
    is_a_date.then_some(date)
}

fn boundary(text: &str, length: usize) -> usize {
    (0..=length.min(text.len()))
        .rev()
        .find(|index| text.is_char_boundary(*index))
        .unwrap_or(0)
}
