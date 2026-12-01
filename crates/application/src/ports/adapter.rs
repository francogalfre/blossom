use std::sync::Arc;

use blossom_domain::request::RequestIdentifier;

use crate::adapter::{AdapterIdentifier, LaunchNumber, StopReason};
use crate::configuration::AdapterCommand;
use crate::event::Event;
use crate::outcome::Outcome;

pub type EventSink = Arc<dyn Fn(Vec<Event>) + Send + Sync>;

pub trait AdapterHost: Send + Sync {
    fn launch(
        &self,
        launch_number: LaunchNumber,
        adapter_identifier: &AdapterIdentifier,
        command: &AdapterCommand,
        sink: EventSink,
    ) -> Result<(), StopReason>;

    fn end(&self, launch_number: LaunchNumber);

    fn shut_down(&self);

    fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome);
}
