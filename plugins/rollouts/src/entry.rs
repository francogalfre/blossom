use blossom_ledger::{Tokens, seconds};
use serde::Deserialize;

const CONTEXT_KIND: &str = "\"turn_context\"";
const RECORD_KIND: &str = "\"token_usage_record\"";
const COUNT_KIND: &str = "\"token_count\"";

pub(crate) enum Entry {
    Context {
        project: Option<String>,
    },
    Record {
        thread: Option<String>,
        response: Option<String>,
        tokens: Tokens,
    },
    Count {
        totals: [u64; 12],
        tokens: Tokens,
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
}

#[derive(Deserialize)]
struct Record {
    thread_id: Option<String>,
    response_id: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: Option<String>,
    info: Option<Info>,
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
    };
    Some((line.timestamp.as_deref().and_then(seconds)?, entry))
}

fn record(line: &str) -> Option<(i64, Entry)> {
    let line = parsed::<Record>(line, "token_usage_record")?;
    let record = line.payload?;
    let entry = Entry::Record {
        thread: record.thread_id,
        response: record.response_id,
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
    let info = event.info?;
    let (total, last) = (info.total_token_usage?, info.last_token_usage?);
    Some((
        time,
        Entry::Count {
            totals: total.joined(last),
            tokens: last.tokens(),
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
