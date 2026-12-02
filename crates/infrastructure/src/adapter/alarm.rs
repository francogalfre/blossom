use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_application::event::Event;
use blossom_application::ports::EventSink;
use blossom_application::signal::Signal;
use blossom_domain::time::EpochMilliseconds;

use super::host::now;

#[derive(Default)]
pub(super) struct Alarm {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    setting: Mutex<Setting>,
    change: Condvar,
}

#[derive(Default)]
struct Setting {
    at: Option<EpochMilliseconds>,
    sink: Option<EventSink>,
    is_watched: bool,
}

impl Alarm {
    pub(super) fn set(&self, at: Option<EpochMilliseconds>, sink: EventSink) {
        let mut setting = lock(&self.shared.setting);
        setting.at = at;
        setting.sink = Some(sink);
        if !setting.is_watched && at.is_some() {
            setting.is_watched = true;
            let shared = Arc::clone(&self.shared);
            thread::spawn(move || shared.watch());
        }
        self.shared.change.notify_all();
    }
}

impl Shared {
    fn watch(&self) {
        let mut setting = lock(&self.setting);
        loop {
            let Some(at) = setting.at else {
                setting = self
                    .change
                    .wait(setting)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            let now = now();
            if now.0 < at.0 {
                let pause = Duration::from_millis(at.0 - now.0);
                setting = self
                    .change
                    .wait_timeout(setting, pause)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
                continue;
            }
            setting.at = None;
            let sink = setting.sink.clone();
            drop(setting);
            if let Some(sink) = sink {
                sink(vec![Event::SignalReceived(Signal::AlarmRang { at: now })]);
            }
            setting = lock(&self.setting);
        }
    }
}

fn lock(setting: &Mutex<Setting>) -> MutexGuard<'_, Setting> {
    setting.lock().unwrap_or_else(PoisonError::into_inner)
}
