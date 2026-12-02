use std::cmp::Reverse;
use std::collections::BTreeMap;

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
const TIMESTAMP_LENGTH: usize = 19;
const TIMESTAMP_SEPARATORS: [(usize, u8); 5] =
    [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')];
const SHORTEST_RECORD: usize = USAGE_FIELD.len() + TIMESTAMP_FIELD.len() + TIMESTAMP_LENGTH;

struct Bounds {
    start: String,
    end: String,
}

#[derive(Default)]
pub(crate) struct Count {
    pub(crate) total: Tokens,
    pub(crate) projects: BTreeMap<String, u64>,
    pub(crate) is_partial: bool,
    responses: BTreeMap<(String, String), Tokens>,
    bytes_read: u64,
    reads: usize,
    lines: usize,
}

impl Count {
    pub(crate) fn of(logs: &[Log], day: Day) -> Self {
        let bounds = Bounds {
            start: day.start(),
            end: day.end(),
        };
        let mut written_that_day: Vec<&Log> = logs
            .iter()
            .filter(|log| {
                i64::try_from(log.modified_seconds)
                    .is_ok_and(|modified| modified >= day.start_seconds())
            })
            .collect();
        written_that_day.sort_by_key(|log| Reverse(log.modified_seconds));
        let mut count = Self::default();
        for log in written_that_day {
            count.read(log, &bounds);
        }
        count
    }

    fn read(&mut self, log: &Log, day: &Bounds) {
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
                reached_an_earlier_day |=
                    timestamp(line).is_some_and(|time| time < day.start.as_str());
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

    fn add(&mut self, line: &str, day: &Bounds, folder: &str) {
        let is_of_the_day = timestamp(line).is_some_and(|time| day.holds(time));
        if !line.contains(USAGE_FIELD) || !is_of_the_day {
            return;
        }
        let Ok(record) = serde_json::from_str::<Record>(line) else {
            return;
        };
        let Some(tokens) = record
            .tokens()
            .filter(|_| record.timestamp().is_some_and(|time| day.holds(time)))
        else {
            return;
        };
        let tokens = match record.key() {
            Some(key) => self.grown(key, tokens),
            None => tokens,
        };
        if tokens.total() == 0 {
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

    fn grown(&mut self, response: (String, String), tokens: Tokens) -> Tokens {
        let counted = self.responses.entry(response).or_default();
        let largest = counted.largest(tokens);
        let grown = largest.beyond(*counted);
        *counted = largest;
        grown
    }
}

impl Bounds {
    fn holds(&self, time: &str) -> bool {
        let time = time.get(..TIMESTAMP_LENGTH).unwrap_or(time);
        self.start.as_str() <= time && time < self.end.as_str()
    }
}

fn timestamp(line: &str) -> Option<&str> {
    let start = line.rfind(TIMESTAMP_FIELD)? + TIMESTAMP_FIELD.len();
    let time = line.get(start..start + TIMESTAMP_LENGTH)?;
    let is_a_time = time.bytes().enumerate().all(|(index, byte)| {
        match TIMESTAMP_SEPARATORS.iter().find(|(at, _)| *at == index) {
            Some((_, separator)) => byte == *separator,
            None => byte.is_ascii_digit(),
        }
    });
    is_a_time.then_some(time)
}

fn boundary(text: &str, length: usize) -> usize {
    (0..=length.min(text.len()))
        .rev()
        .find(|index| text.is_char_boundary(*index))
        .unwrap_or(0)
}
