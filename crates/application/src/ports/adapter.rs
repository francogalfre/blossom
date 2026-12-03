use std::sync::Arc;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::request::RequestIdentifier;
use blossom_domain::time::EpochMilliseconds;

use crate::acting::SessionCall;
use crate::adapter::{AdapterIdentifier, LaunchNumber, StopReason};
use crate::changed::ChangesRead;
use crate::configuration::AdapterSource;
use crate::event::Event;
use crate::outcome::Outcome;
use crate::package::PackageTrust;

pub type EventSink = Arc<dyn Fn(Vec<Event>) + Send + Sync>;

pub trait AdapterHost: Send + Sync {
    fn launch(
        &self,
        launch_number: LaunchNumber,
        adapter_identifier: &AdapterIdentifier,
        source: &AdapterSource,
        trust: &PackageTrust,
        sink: EventSink,
    ) -> Result<(), StopReason>;

    fn end(&self, launch_number: LaunchNumber);

    fn shut_down(&self);

    fn answer(&self, request_identifier: &RequestIdentifier, outcome: &Outcome);

    fn act(&self, launch_number: LaunchNumber, call: SessionCall);
    fn read_limits(&self, launch_number: LaunchNumber, agent_identifier: &AgentIdentifier);
    fn read_changes(&self, launch_number: LaunchNumber, read: &ChangesRead);

    fn schedule_limits(&self, at: Option<EpochMilliseconds>, sink: EventSink);
}
