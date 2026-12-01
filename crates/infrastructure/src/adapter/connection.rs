use std::io::Write;
use std::process::ChildStdin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use serde::Serialize;

pub(super) struct Connection {
    lines: Mutex<Option<Sender<Vec<u8>>>>,
    unwritten_bytes: Arc<AtomicUsize>,
    most_unwritten_bytes: usize,
    has_overflowed: AtomicBool,
}

impl Connection {
    pub(super) fn open(mut input: ChildStdin, most_unwritten_bytes: usize) -> Self {
        let (lines, written) = mpsc::channel::<Vec<u8>>();
        let unwritten_bytes = Arc::new(AtomicUsize::new(0));
        let writing = Arc::clone(&unwritten_bytes);
        thread::spawn(move || {
            for line in written {
                if input.write_all(&line).is_err() {
                    return;
                }
                writing.fetch_sub(line.len(), Ordering::Relaxed);
            }
        });
        Self {
            lines: Mutex::new(Some(lines)),
            unwritten_bytes,
            most_unwritten_bytes,
            has_overflowed: AtomicBool::new(false),
        }
    }

    pub(super) fn send(&self, message: &impl Serialize) {
        let Ok(mut line) = serde_json::to_vec(message) else {
            return;
        };
        line.push(b'\n');
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(sender) = lines.as_ref() else {
            return;
        };
        let unwritten = self
            .unwritten_bytes
            .fetch_add(line.len(), Ordering::Relaxed)
            + line.len();
        if unwritten > self.most_unwritten_bytes {
            self.has_overflowed.store(true, Ordering::Relaxed);
            lines.take();
            return;
        }
        let _ = sender.send(line);
    }

    pub(super) fn has_overflowed(&self) -> bool {
        self.has_overflowed.load(Ordering::Relaxed)
    }

    pub(super) fn close(&self) {
        self.lines
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::Duration;

    use super::*;

    const ROOMY: usize = 1 << 30;

    #[test]
    fn sending_to_an_adapter_that_does_not_read_never_waits() {
        let mut deaf = Command::new("sleep")
            .arg("600")
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let connection = Connection::open(deaf.stdin.take().unwrap(), ROOMY);
        let (sent, has_sent) = mpsc::channel();

        thread::spawn(move || {
            let message = "x".repeat(1024);
            for _ in 0..1024 {
                connection.send(&message);
            }
            let _ = sent.send(connection.has_overflowed());
        });
        let waited = has_sent.recv_timeout(Duration::from_secs(5));
        let _ = deaf.kill();
        let _ = deaf.wait();

        assert_eq!(waited, Ok(false));
    }

    #[test]
    fn what_an_adapter_leaves_unread_past_the_limit_closes_the_connection() {
        let mut deaf = Command::new("sleep")
            .arg("600")
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let connection = Connection::open(deaf.stdin.take().unwrap(), 1 << 16);

        let message = "x".repeat(1024);
        let mut sent_count = 0;
        while !connection.has_overflowed() && sent_count < 1024 {
            connection.send(&message);
            sent_count += 1;
        }
        let _ = deaf.kill();
        let _ = deaf.wait();

        assert!(connection.has_overflowed());
        assert!(sent_count < 1024);
        assert!(connection.lines.lock().unwrap().is_none());
    }

    #[test]
    fn closing_ends_the_input_after_what_was_sent_before() {
        let mut echo = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let connection = Connection::open(echo.stdin.take().unwrap(), ROOMY);

        connection.send(&"first");
        connection.send(&"second");
        connection.close();
        let mut echoed = String::new();
        let _ = echo.stdout.take().unwrap().read_to_string(&mut echoed);
        let _ = echo.wait();

        assert_eq!(echoed, "\"first\"\n\"second\"\n");
    }
}
