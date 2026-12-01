use std::sync::{Arc, PoisonError};
use std::time::Instant;

use blossom_protocol::plugin::Moment;
use wasmtime::{Error, Memory, ResourceLimiter, Result};

use super::super::capabilities::{CallTime, Capabilities};
use super::super::wasm::MAXIMUM_MEMORY_PAGES;
use super::exports::Exports;

const PAGE_SIZE: usize = 64 * 1024;
const MAXIMUM_TABLE_ENTRIES: usize = 65_536;

pub(super) struct State {
    pub(super) capabilities: Arc<Capabilities>,
    pub(super) deadline: Instant,
    pub(super) is_out_of_memory: bool,
    call_time: CallTime,
    memory: Option<Memory>,
    exports: Option<Exports>,
    bytes_left: usize,
}

impl State {
    pub(super) fn new(capabilities: Arc<Capabilities>, call_time: &CallTime) -> Self {
        Self {
            capabilities,
            deadline: Instant::now(),
            is_out_of_memory: false,
            call_time: Arc::clone(call_time),
            memory: None,
            exports: None,
            bytes_left: budget(),
        }
    }

    pub(super) fn found(&mut self, memory: Memory, exports: Exports) {
        self.memory = Some(memory);
        self.exports = Some(exports);
    }

    pub(super) fn count_memory_again(&mut self) {
        self.bytes_left = budget();
    }

    pub(super) fn memory(&self) -> Result<Memory> {
        self.memory
            .ok_or_else(|| Error::msg("the engine has no memory yet"))
    }

    pub(super) fn exports(&self) -> Result<Exports> {
        self.exports
            .clone()
            .ok_or_else(|| Error::msg("the engine has not started yet"))
    }

    pub(super) fn moment(&self) -> Option<Moment> {
        let told = *self
            .call_time
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        told.ok()
    }
}

impl ResourceLimiter for State {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> Result<bool> {
        let growth = desired.saturating_sub(current);
        if growth > self.bytes_left {
            self.is_out_of_memory = true;
            return Ok(false);
        }
        self.bytes_left -= growth;
        Ok(true)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> Result<bool> {
        Ok(desired <= MAXIMUM_TABLE_ENTRIES)
    }
}

fn budget() -> usize {
    MAXIMUM_MEMORY_PAGES as usize * PAGE_SIZE
}
