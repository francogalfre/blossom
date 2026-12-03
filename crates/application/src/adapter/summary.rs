use blossom_domain::agent::AgentIdentity;

use crate::acting::ActingAgent;
use crate::acting::changes::acting_agents;

use super::{Adapter, AdapterActivity, AdapterIdentifier, AdapterOrigin, AdapterStatus};
use crate::configuration::AdapterSource;
use crate::connection::{AgentConnection, IncludedAdapter};
use crate::package::PackageVersion;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterSummary {
    pub identifier: AdapterIdentifier,
    pub name: String,
    pub command_line: String,
    pub origin: AdapterOrigin,
    pub version: Option<PackageVersion>,
    pub agent: Option<AgentIdentity>,
    pub activity: AdapterActivity,
    pub is_on: bool,
    pub can_be_removed: bool,
    pub can_be_disconnected: bool,
    pub connection: Option<AgentConnection>,
    pub is_working: bool,
    pub acting: Vec<ActingAgent>,
}

impl AdapterSummary {
    pub fn all(state: &NotchState) -> Vec<Self> {
        state
            .adapters
            .iter()
            .map(|adapter| Self::project(state, adapter))
            .collect()
    }

    fn project(state: &NotchState, adapter: &Adapter) -> Self {
        let agent = adapter.agent_identifiers.first().and_then(|identifier| {
            state
                .agents
                .iter()
                .find(|agent| &agent.identifier == identifier)
        });
        let origin = adapter.origin();
        let included = origin.included();
        Self {
            identifier: adapter.identifier.clone(),
            name: adapter.name(),
            command_line: adapter.source.line(),
            version: match &adapter.source {
                AdapterSource::Package { identifier, .. } => state
                    .packages
                    .package(identifier)
                    .map(|package| package.version),
                AdapterSource::Command(_) => None,
            },
            origin,
            agent: agent
                .cloned()
                .or_else(|| included.map(IncludedAdapter::identity)),
            activity: activity(state, adapter),
            is_on: adapter.status != AdapterStatus::Off,
            can_be_removed: adapter.status == AdapterStatus::Off && included.is_none(),
            can_be_disconnected: adapter.status == AdapterStatus::Off
                && included.is_some_and(|included| !state.connections.is_working(included)),
            connection: included.map(|included| state.connections.of(included)),
            is_working: included.is_some_and(|included| state.connections.is_working(included)),
            acting: acting_agents(state, adapter),
        }
    }
}

fn activity(state: &NotchState, adapter: &Adapter) -> AdapterActivity {
    match adapter.status {
        AdapterStatus::Off => AdapterActivity::Off,
        AdapterStatus::Starting => AdapterActivity::Starting,
        AdapterStatus::Stopped(reason) => AdapterActivity::Stopped(reason),
        AdapterStatus::Running => {
            let session_count = state
                .sessions
                .iter()
                .filter(|session| adapter.session_identifiers.contains(&session.identifier))
                .count();
            if session_count == 0 {
                AdapterActivity::Idle
            } else {
                AdapterActivity::Active { session_count }
            }
        }
    }
}
