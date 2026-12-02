use blossom_domain::agent::AgentIdentity;

use crate::configuration::AdapterOrigin;
use crate::connection::{IncludedAdapter, Installation};
use crate::preferences::Shortcut;
use crate::state::{IntroductionStep, NotchState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Introduction {
    pub step: IntroductionStep,
    pub position: usize,
    pub count: usize,
    pub agents: Vec<IntroducedAgent>,
    pub chosen: Vec<AgentIdentity>,
    pub shortcut: Shortcut,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntroducedAgent {
    pub adapter: IncludedAdapter,
    pub identity: AgentIdentity,
    pub installation: Installation,
    pub is_marked: bool,
}

impl Introduction {
    pub fn project(state: &NotchState) -> Option<Self> {
        let step = state.introduction.filter(|_| !state.is_concealed())?;
        let connections = &state.connections;

        Some(Self {
            step,
            position: step.position(),
            count: IntroductionStep::ALL.len(),
            agents: IncludedAdapter::AGENTS
                .into_iter()
                .map(|adapter| IntroducedAgent {
                    adapter,
                    identity: adapter.identity(),
                    installation: connections.of(adapter).installation,
                    is_marked: connections.is_marked(adapter),
                })
                .collect(),
            chosen: IncludedAdapter::AGENTS
                .into_iter()
                .filter(|&adapter| match step {
                    IntroductionStep::Welcome => false,
                    IntroductionStep::Agents => connections.is_marked(adapter),
                    IntroductionStep::Keyboard => {
                        connections.is_working(adapter) || is_configured(state, adapter)
                    }
                })
                .map(IncludedAdapter::identity)
                .collect(),
            shortcut: state.preferences.command_shortcut.clone(),
        })
    }
}

fn is_configured(state: &NotchState, adapter: IncludedAdapter) -> bool {
    state
        .adapters
        .iter()
        .any(|configured| configured.origin == AdapterOrigin::Included(adapter))
}
