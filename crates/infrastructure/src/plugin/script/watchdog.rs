use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use wasmtime::Engine;

const TICK: Duration = Duration::from_millis(10);

pub(super) struct Watchdog {
    finished: Option<Sender<()>>,
    watching: Option<JoinHandle<()>>,
}

impl Watchdog {
    pub(super) fn start(engine: Engine, deadline: Instant) -> Self {
        let (finished, waiting) = mpsc::channel::<()>();
        let watching = thread::spawn(move || {
            let mut patience = deadline.saturating_duration_since(Instant::now());
            loop {
                match waiting.recv_timeout(patience) {
                    Err(RecvTimeoutError::Timeout) => {
                        engine.increment_epoch();
                        patience = TICK;
                    }
                    Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
        Self {
            finished: Some(finished),
            watching: Some(watching),
        }
    }
}

impl Drop for Watchdog {
    fn drop(&mut self) {
        drop(self.finished.take());
        if let Some(watching) = self.watching.take() {
            let _ = watching.join();
        }
    }
}
