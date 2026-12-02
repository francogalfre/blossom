use blossom_plugin::files;

use crate::date;
use crate::lines::Lines;
use crate::log::Log;
use crate::tally::Tally;

const WINDOW: u64 = 1024 * 1024;
const MAXIMUM_BYTES: u64 = 8 * 1024 * 1024;
const MAXIMUM_READS: usize = 400;
const MAXIMUM_LINES: usize = 100_000;

pub struct Reader {
    start_seconds: i64,
    bytes_read: u64,
    reads: usize,
    lines: usize,
    read_in_part_before: Option<i64>,
}

impl Reader {
    pub fn new(tally: &Tally) -> Self {
        Self {
            start_seconds: tally.span().start_seconds(),
            bytes_read: 0,
            reads: 0,
            lines: 0,
            read_in_part_before: None,
        }
    }

    pub fn read(&mut self, log: &Log, lines: &mut impl Lines) {
        let shortest = lines.shortest();
        let mut end = log.size;
        let mut carried = String::new();
        let mut window = 0;
        loop {
            let from = end.saturating_sub(WINDOW);
            let read = WINDOW.min(log.size - from);
            if self.reads == MAXIMUM_READS || self.bytes_read + read > MAXIMUM_BYTES {
                return self.stopped(log);
            }
            self.reads += 1;
            self.bytes_read += read;
            let Ok(mut text) = files::read_window(&log.path, from) else {
                return self.stopped(log);
            };
            text.truncate(boundary(&text, (end - from) as usize));
            text.push_str(&carried);
            let first_whole_line = match from {
                0 => 0,
                _ => text.find('\n').map_or(text.len(), |index| index + 1),
            };
            let mut reached_an_earlier_time = false;
            for line in text[first_whole_line..]
                .lines()
                .filter(|line| line.len() >= shortest)
            {
                if self.lines == MAXIMUM_LINES {
                    return self.stopped(log);
                }
                self.lines += 1;
                reached_an_earlier_time |=
                    date::stamped(line).is_some_and(|seconds| seconds < self.start_seconds);
                lines.line(window, line);
            }
            if from == 0 || reached_an_earlier_time {
                return;
            }
            carried = match first_whole_line as u64 > WINDOW {
                true => {
                    self.stopped(log);
                    String::new()
                }
                false => text[..first_whole_line].to_owned(),
            };
            end = from;
            window += 1;
        }
    }

    pub fn mark(&self, tally: &mut Tally) {
        if let Some(before) = self.read_in_part_before {
            tally.read_in_part_before(before);
        }
    }

    fn stopped(&mut self, log: &Log) {
        let modified = log.modified();
        self.read_in_part_before = Some(self.read_in_part_before.unwrap_or(i64::MIN).max(modified));
    }
}

fn boundary(text: &str, length: usize) -> usize {
    (0..=length.min(text.len()))
        .rev()
        .find(|index| text.is_char_boundary(*index))
        .unwrap_or(0)
}
