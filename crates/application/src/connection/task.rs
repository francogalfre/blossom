use super::{ConnectionIntent, IncludedAdapter, RepositoryListing, Work};
use crate::event::Event;
use crate::intent::Intent;
use crate::package::PackageTrust;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionTask {
    Inspect(PackageTrust),
    Connect {
        adapter: IncludedAdapter,
        arguments: Vec<String>,
        trust: PackageTrust,
    },
    Disconnect {
        adapter: IncludedAdapter,
        trust: PackageTrust,
    },
    ListRepositories(PackageTrust),
}

pub fn connection_tasks(
    previous_state: &NotchState,
    event: &Event,
    current_state: &NotchState,
) -> Vec<ConnectionTask> {
    let previous = &previous_state.connections;
    let current = &current_state.connections;
    let trust = current_state.package_trust();
    let is_asked = matches!(
        event,
        Event::IntentReceived(Intent::ManageConnection(ConnectionIntent::Inspect))
    );
    let has_another_package = previous_state.packages.packages()
        != current_state.packages.packages()
        || previous_state.package_trust() != trust;
    let inspection =
        (is_asked || has_another_package).then(|| ConnectionTask::Inspect(trust.clone()));
    let listing = (previous.repositories != RepositoryListing::Reading
        && current.repositories == RepositoryListing::Reading)
        .then(|| ConnectionTask::ListRepositories(trust.clone()));
    let work = current
        .working
        .iter()
        .filter(|(adapter, _)| !previous.working.contains_key(adapter))
        .map(|(&adapter, work)| match work {
            Work::Connecting { arguments } => ConnectionTask::Connect {
                adapter,
                arguments: arguments.clone(),
                trust: trust.clone(),
            },
            Work::Disconnecting => ConnectionTask::Disconnect {
                adapter,
                trust: trust.clone(),
            },
        });
    inspection.into_iter().chain(listing).chain(work).collect()
}
