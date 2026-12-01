use std::io::Write;
use std::process::ChildStdin;
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, PoisonError};
use std::thread;

use serde::Serialize;

pub(super) struct Connection {
    lines: Mutex<Option<Sender<Vec<u8>>>>,
}

impl Connection {
    pub(super) fn open(mut input: ChildStdin) -> Self {
        let (lines, written) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            for line in written {
                if input.write_all(&line).is_err() {
                    return;
                }
            }
        });
        Self {
            lines: Mutex::new(Some(lines)),
        }
    }

    pub(super) fn send(&self, message: &impl Serialize) {
        let Ok(mut line) = serde_json::to_vec(message) else {
            return;
        };
        line.push(b'\n');
        if let Some(lines) = self
            .lines
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = lines.send(line);
        }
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

    #[test]
    fn sending_to_an_adapter_that_does_not_read_never_waits() {
        let mut deaf = Command::new("sleep")
            .arg("600")
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let connection = Connection::open(deaf.stdin.take().unwrap());
        let (sent, has_sent) = mpsc::channel();

        thread::spawn(move || {
            let message = "x".repeat(1024);
            for _ in 0..1024 {
                connection.send(&message);
            }
            let _ = sent.send(());
        });
        let waited = has_sent.recv_timeout(Duration::from_secs(5));
        let _ = deaf.kill();
        let _ = deaf.wait();

        assert_eq!(waited, Ok(()));
    }

    #[test]
    fn closing_ends_the_input_after_what_was_sent_before() {
        let mut echo = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let connection = Connection::open(echo.stdin.take().unwrap());

        connection.send(&"first");
        connection.send(&"second");
        connection.close();
        let mut echoed = String::new();
        let _ = echo.stdout.take().unwrap().read_to_string(&mut echoed);
        let _ = echo.wait();

        assert_eq!(echoed, "\"first\"\n\"second\"\n");
    }
}
