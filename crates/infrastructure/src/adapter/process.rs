use std::process::Child;
use std::sync::{Arc, Mutex, PoisonError};

use super::connection::Connection;

pub(super) struct AdapterProcess {
    pub connection: Arc<Connection>,
    child: Mutex<Child>,
}

impl AdapterProcess {
    pub(super) fn new(connection: Arc<Connection>, child: Child) -> Self {
        Self {
            connection,
            child: Mutex::new(child),
        }
    }

    pub(super) fn end(&self) {
        let mut child = self.child.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = child.kill();
        let _ = child.wait();
    }
}
