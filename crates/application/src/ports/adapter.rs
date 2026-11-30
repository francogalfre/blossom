use std::sync::Arc;

use thiserror::Error;

use crate::configuration::AdapterCommand;
use crate::event::Event;

pub type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

pub trait AdapterHost {
    fn launch(&self, command: &AdapterCommand, sink: EventSink) -> Result<(), AdapterError>;
}

#[derive(Debug, Error)]
#[error("could not launch adapter `{program}`: {reason}")]
pub struct AdapterError {
    pub program: String,
    pub reason: String,
}
