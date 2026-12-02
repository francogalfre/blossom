use super::{ConnectionIntent, IncludedAdapter, RepositoryListing, Work};
use crate::event::Event;
use crate::intent::Intent;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionTask {
    Inspect,
    Connect {
        adapter: IncludedAdapter,
        arguments: Vec<String>,
    },
    Disconnect(IncludedAdapter),
    ListRepositories,
}

pub fn connection_tasks(
    previous_state: &NotchState,
    event: &Event,
    current_state: &NotchState,
) -> Vec<ConnectionTask> {
    let previous = &previous_state.connections;
    let current = &current_state.connections;
    let inspection = matches!(
        event,
        Event::IntentReceived(Intent::ManageConnection(ConnectionIntent::Inspect))
    )
    .then_some(ConnectionTask::Inspect);
    let listing = (previous.repositories != RepositoryListing::Reading
        && current.repositories == RepositoryListing::Reading)
        .then_some(ConnectionTask::ListRepositories);
    let work = current
        .working
        .iter()
        .filter(|(adapter, _)| !previous.working.contains_key(adapter))
        .map(|(&adapter, work)| match work {
            Work::Connecting { arguments } => ConnectionTask::Connect {
                adapter,
                arguments: arguments.clone(),
            },
            Work::Disconnecting => ConnectionTask::Disconnect(adapter),
        });
    inspection.into_iter().chain(listing).chain(work).collect()
}
