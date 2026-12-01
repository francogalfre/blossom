use std::io::{self, ErrorKind, Write};
use std::process::ChildStdin;
use std::sync::{Mutex, PoisonError};

use serde::Serialize;

pub(super) struct Connection {
    input: Mutex<Option<ChildStdin>>,
}

impl Connection {
    pub(super) fn new(input: ChildStdin) -> Self {
        Self {
            input: Mutex::new(Some(input)),
        }
    }

    pub(super) fn send(&self, message: &impl Serialize) -> io::Result<()> {
        let mut line = serde_json::to_vec(message)?;
        line.push(b'\n');
        self.input
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
            .ok_or(ErrorKind::BrokenPipe)?
            .write_all(&line)
    }

    pub(super) fn close(&self) {
        self.input
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }
}
