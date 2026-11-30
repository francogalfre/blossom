use blossom_domain::agent::AgentIdentity;
use blossom_domain::priority::Priority;

use super::NotchState;

const MAXIMUM_TILE_COUNT: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ear {
    pub tiles: Vec<AgentIdentity>,
    pub overflow_count: usize,
    pub priority: Priority,
}

impl From<&NotchState> for Ear {
    fn from(state: &NotchState) -> Self {
        let mut active_agents = state.agents.iter().filter(|agent| {
            state
                .sessions
                .iter()
                .any(|session| session.agent_identifier == agent.identifier)
        });
        let tiles = active_agents
            .by_ref()
            .take(MAXIMUM_TILE_COUNT)
            .cloned()
            .collect();

        Self {
            tiles,
            overflow_count: active_agents.count(),
            priority: priority(state),
        }
    }
}

fn priority(state: &NotchState) -> Priority {
    if !state.requests.is_empty() {
        return Priority::NeedsYou;
    }
    state
        .sessions
        .iter()
        .map(|session| session.status.priority())
        .max()
        .unwrap_or(Priority::Routine)
}
