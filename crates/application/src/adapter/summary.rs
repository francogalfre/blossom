use std::path::Path;

use blossom_domain::agent::AgentIdentity;

use super::{Adapter, AdapterIdentifier, AdapterStatus, StopReason};
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterSummary {
    pub identifier: AdapterIdentifier,
    pub name: String,
    pub command_line: String,
    pub agent: Option<AgentIdentity>,
    pub activity: AdapterActivity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterActivity {
    Off,
    Starting,
    Idle,
    Active { session_count: usize },
    Stopped(StopReason),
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
        Self {
            identifier: adapter.identifier.clone(),
            name: adapter
                .display_name
                .clone()
                .unwrap_or_else(|| name_of(&adapter.command.program)),
            command_line: adapter.command.line(),
            agent: agent.cloned(),
            activity: activity(state, adapter),
        }
    }
}

fn name_of(program: &str) -> String {
    Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program)
        .to_owned()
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
                .filter(|session| {
                    adapter
                        .agent_identifiers
                        .contains(&session.agent_identifier)
                })
                .count();
            if session_count == 0 {
                AdapterActivity::Idle
            } else {
                AdapterActivity::Active { session_count }
            }
        }
    }
}
