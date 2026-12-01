use std::sync::Arc;

use blossom_domain::request::RequestIdentifier;

use crate::adapter::{AdapterIdentifier, StopReason};
use crate::configuration::AdapterCommand;
use crate::event::Event;
use crate::outcome::Outcome;

pub type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

pub trait AdapterHost: Send + Sync {
    fn launch(
        &self,
        adapter_identifier: &AdapterIdentifier,
        command: &AdapterCommand,
        sink: EventSink,
    ) -> Result<(), StopReason>;

    fn stop(&self, adapter_identifier: &AdapterIdentifier);

    fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome);
}
