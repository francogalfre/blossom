use std::io::{self, Write};
use std::process::ChildStdin;
use std::sync::{Mutex, PoisonError};

use serde::Serialize;

pub(super) struct Connection {
    input: Mutex<ChildStdin>,
}

impl Connection {
    pub(super) fn new(input: ChildStdin) -> Self {
        Self {
            input: Mutex::new(input),
        }
    }

    pub(super) fn send(&self, message: &impl Serialize) -> io::Result<()> {
        let mut line = serde_json::to_vec(message)?;
        line.push(b'\n');
        self.input
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write_all(&line)
    }
}
