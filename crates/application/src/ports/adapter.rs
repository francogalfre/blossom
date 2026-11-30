use std::sync::Arc;

use blossom_domain::request::RequestIdentifier;
use thiserror::Error;

use crate::configuration::AdapterCommand;
use crate::event::Event;
use crate::outcome::Outcome;

pub type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

pub trait AdapterHost: Send + Sync {
    fn launch(&self, command: &AdapterCommand, sink: EventSink) -> Result<(), AdapterError>;

    fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome);
}

#[derive(Debug, Error)]
#[error("could not launch adapter `{program}`: {reason}")]
pub struct AdapterError {
    pub program: String,
    pub reason: String,
}
