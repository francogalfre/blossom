use blossom_domain::agent::AgentIdentifier;

use crate::limits::LimitWindow;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownLimit {
    pub window: LimitWindow,
    pub is_past_the_threshold: bool,
}

impl ShownLimit {
    pub fn of(state: &NotchState, agent_identifier: &AgentIdentifier) -> Vec<Self> {
        state
            .limits
            .iter()
            .filter(|agent| &agent.agent_identifier == agent_identifier && agent.source.is_some())
            .flat_map(|agent| &agent.windows)
            .map(|window| Self::shown(state, window.clone()))
            .collect()
    }

    pub fn shown(state: &NotchState, window: LimitWindow) -> Self {
        let threshold = state.preferences.limit_threshold.percent();
        Self {
            is_past_the_threshold: threshold
                .is_some_and(|threshold| window.used_percent >= threshold),
            window,
        }
    }
}
