use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use blossom_application::event::Event;
use blossom_application::ports::EventSink;
use serde::Deserialize;

use super::awaited::AwaitedCall;
use super::connection::Connection;

pub(super) struct Calls {
    pub connection: Arc<Connection>,
    pub sink: EventSink,
    awaited: Mutex<HashMap<u64, AwaitedCall>>,
    issued_count: Mutex<u64>,
}

#[derive(Deserialize)]
struct Answer {
    id: u64,
}

impl Calls {
    pub(super) fn new(connection: Arc<Connection>, sink: EventSink) -> Self {
        Self {
            connection,
            sink,
            awaited: Mutex::default(),
            issued_count: Mutex::default(),
        }
    }

    pub(super) fn issue(&self, call: AwaitedCall) -> u64 {
        let mut issued_count = lock(&self.issued_count);
        *issued_count += 1;
        lock(&self.awaited).insert(*issued_count, call);
        *issued_count
    }

    pub(super) fn take(&self, wire_identifier: u64) -> Option<AwaitedCall> {
        lock(&self.awaited).remove(&wire_identifier)
    }

    pub(super) fn answer(&self, line: &str) -> Option<Event> {
        let answer = serde_json::from_str::<Answer>(line).ok()?;
        self.take(answer.id).map(|call| call.answered_by(line))
    }
}

fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
