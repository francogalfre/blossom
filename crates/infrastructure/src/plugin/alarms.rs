use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_application::event::Event;
use blossom_application::plugin::{PluginIdentifier, PluginReport};
use blossom_application::ports::EventSink;

use super::clock::Clock;

const LONGEST_WAIT: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(super) struct Alarms {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    alarms: BTreeMap<PluginIdentifier, u64>,
    is_ended: bool,
}

impl Alarms {
    pub(super) fn start(&self, clock: Arc<dyn Clock>, sink: EventSink) {
        let shared = Arc::clone(&self.shared);
        thread::spawn(move || shared.ring(clock.as_ref(), &sink));
    }

    pub(super) fn arm(&self, identifier: PluginIdentifier, at: Option<u64>) {
        let mut state = self.shared.lock();
        match at {
            Some(at) => state.alarms.insert(identifier, at),
            None => state.alarms.remove(&identifier),
        };
        self.shared.changed.notify_all();
    }
}

impl Drop for Alarms {
    fn drop(&mut self) {
        self.shared.lock().is_ended = true;
        self.shared.changed.notify_all();
    }
}

impl Shared {
    fn ring(&self, clock: &dyn Clock, sink: &EventSink) {
        let mut state = self.lock();
        while !state.is_ended {
            let earliest = state
                .alarms
                .iter()
                .min_by_key(|(_, at)| **at)
                .map(|(identifier, at)| (identifier.clone(), *at));
            let Some((identifier, at)) = earliest else {
                state = self
                    .changed
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            let wait = match clock.now() {
                Ok(now) if at <= now.seconds => {
                    state.alarms.remove(&identifier);
                    drop(state);
                    sink(vec![Event::PluginReported(PluginReport::Due {
                        identifier,
                        at,
                        moment: now.seconds,
                    })]);
                    state = self.lock();
                    continue;
                }
                Ok(now) => Duration::from_secs(at - now.seconds).min(LONGEST_WAIT),
                Err(_) => LONGEST_WAIT,
            };
            state = self
                .changed
                .wait_timeout(state, wait)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
