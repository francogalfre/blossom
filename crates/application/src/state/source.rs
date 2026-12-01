use blossom_domain::agent::AgentIdentity;
use blossom_domain::lookalike::skeleton;
use blossom_domain::session::Session;

use super::NotchState;
use crate::adapter::{Adapter, AdapterStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestSource {
    pub adapter_name: Option<String>,
    pub position: Option<usize>,
    pub is_lookalike: bool,
}

impl RequestSource {
    pub fn of(state: &NotchState, session: &Session, agent: &AgentIdentity) -> Self {
        let claimed = state
            .adapters
            .iter()
            .enumerate()
            .find(|(_, adapter)| adapter.session_identifiers.contains(&session.identifier));
        let Some((index, adapter)) = claimed else {
            return Self {
                adapter_name: None,
                position: None,
                is_lookalike: true,
            };
        };
        let name = adapter.name();
        let others: Vec<&Adapter> = state
            .adapters
            .iter()
            .filter(|other| other.identifier != adapter.identifier)
            .filter(|other| other.status != AdapterStatus::Off)
            .collect();
        let is_named_like_another = others
            .iter()
            .any(|other| skeleton(&other.name()) == skeleton(&name));
        let is_drawn_like_another = state
            .agents
            .iter()
            .filter(|other| others.iter().any(|owner| is_announced_by(owner, other)))
            .any(|other| agent.looks_like(other));
        Self {
            adapter_name: Some(name),
            position: Some(index + 1),
            is_lookalike: is_named_like_another || is_drawn_like_another,
        }
    }
}

fn is_announced_by(adapter: &Adapter, agent: &AgentIdentity) -> bool {
    agent
        .identifier
        .0
        .strip_prefix(adapter.identifier.0.as_str())
        .is_some_and(|rest| rest.starts_with('/'))
}
