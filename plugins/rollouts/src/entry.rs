use blossom_ledger::{Tokens, seconds};
use serde::Deserialize;

use crate::limits::Limits;
use crate::window::Window;

const CONTEXT_KIND: &str = "\"turn_context\"";
const RECORD_KIND: &str = "\"token_usage_record\"";
const COUNT_KIND: &str = "\"token_count\"";
const MAIN_LIMIT: &str = "codex";

pub(crate) enum Entry {
    Context {
        project: Option<String>,
        model: Option<String>,
    },
    Record {
        thread: Option<String>,
        response: Option<String>,
        model: Option<String>,
        tokens: Tokens,
    },
    Count {
        totals: Option<[u64; 12]>,
        tokens: Option<Tokens>,
        limits: Option<Limits>,
    },
}

#[derive(Deserialize)]
struct Line<Payload> {
    timestamp: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    payload: Option<Payload>,
}

#[derive(Deserialize)]
struct Context {
    cwd: Option<String>,
    model: Option<String>,
}

#[derive(Deserialize)]
struct Record {
    thread_id: Option<String>,
    response_id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: Option<String>,
    info: Option<Info>,
    rate_limits: Option<Snapshot>,
}

#[derive(Deserialize)]
struct Info {
    total_token_usage: Option<Usage>,
    last_token_usage: Option<Usage>,
}

#[derive(Clone, Copy, Deserialize)]
struct Usage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    cached_input_tokens: u64,
    #[serde(default)]
    cache_write_input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    reasoning_output_tokens: u64,
    #[serde(default)]
    total_tokens: u64,
}

#[derive(Deserialize)]
struct Snapshot {
    limit_id: Option<String>,
    primary: Option<Reading>,
    secondary: Option<Reading>,
}

#[derive(Clone, Copy, Deserialize)]
struct Reading {
    used_percent: f64,
    window_minutes: Option<i64>,
    resets_at: Option<i64>,
}

impl Entry {
    pub(crate) fn read(line: &str) -> Option<(i64, Self)> {
        let context = || line.contains(CONTEXT_KIND).then(|| context(line)).flatten();
        let record = || line.contains(RECORD_KIND).then(|| record(line)).flatten();
        let count = || line.contains(COUNT_KIND).then(|| count(line)).flatten();
        context().or_else(record).or_else(count)
    }
}

fn context(line: &str) -> Option<(i64, Entry)> {
    let line = parsed::<Context>(line, "turn_context")?;
    let context = line.payload?;
    let entry = Entry::Context {
        project: context.cwd.as_deref().and_then(last_folder),
        model: context.model,
    };
    Some((line.timestamp.as_deref().and_then(seconds)?, entry))
}

fn record(line: &str) -> Option<(i64, Entry)> {
    let line = parsed::<Record>(line, "token_usage_record")?;
    let record = line.payload?;
    let entry = Entry::Record {
        thread: record.thread_id,
        response: record.response_id,
        model: record.model,
        tokens: record.usage?.tokens(),
    };
    Some((line.timestamp.as_deref().and_then(seconds)?, entry))
}

fn count(line: &str) -> Option<(i64, Entry)> {
    let line = parsed::<Event>(line, "event_msg")?;
    let event = line.payload?;
    if event.kind.as_deref() != Some("token_count") {
        return None;
    }
    let time = line.timestamp.as_deref().and_then(seconds)?;
    let (totals, tokens) = match event.info {
        Some(Info {
            total_token_usage: Some(total),
            last_token_usage: Some(last),
        }) => (Some(total.joined(last)), Some(last.tokens())),
        _ => (None, None),
    };
    let limits = event
        .rate_limits
        .filter(|snapshot| {
            snapshot
                .limit_id
                .as_deref()
                .is_none_or(|limit| limit == MAIN_LIMIT)
        })
        .map(|snapshot| Limits {
            seconds: time,
            windows: [snapshot.primary, snapshot.secondary]
                .into_iter()
                .flatten()
                .map(|reading| Window {
                    minutes: reading.window_minutes,
                    used_percent: reading.used_percent,
                    resets_at: reading.resets_at,
                })
                .collect(),
        })
        .filter(|limits| !limits.windows.is_empty());
    Some((
        time,
        Entry::Count {
            totals,
            tokens,
            limits,
        },
    ))
}

impl Usage {
    fn tokens(self) -> Tokens {
        Tokens {
            input: self
                .input_tokens
                .saturating_sub(self.cached_input_tokens)
                .saturating_sub(self.cache_write_input_tokens),
            output: self.output_tokens,
            cache_read: self.cached_input_tokens,
            cache_written: self.cache_write_input_tokens,
            cache_written_short: 0,
            cache_written_long: 0,
        }
    }

    fn joined(self, last: Self) -> [u64; 12] {
        [
            self.input_tokens,
            self.cached_input_tokens,
            self.cache_write_input_tokens,
            self.output_tokens,
            self.reasoning_output_tokens,
            self.total_tokens,
            last.input_tokens,
            last.cached_input_tokens,
            last.cache_write_input_tokens,
            last.output_tokens,
            last.reasoning_output_tokens,
            last.total_tokens,
        ]
    }
}

fn parsed<Payload: for<'de> Deserialize<'de>>(line: &str, kind: &str) -> Option<Line<Payload>> {
    serde_json::from_str::<Line<Payload>>(line)
        .ok()
        .filter(|line| line.kind.as_deref() == Some(kind))
}

fn last_folder(path: &str) -> Option<String> {
    path.rsplit('/')
        .find(|component| !component.is_empty())
        .map(str::to_owned)
}
