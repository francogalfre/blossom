use std::collections::{HashMap, HashSet};

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use super::{ActingFailure, Action, ActionRequest, Capabilities, Prompt};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActingState {
    pub capabilities: HashMap<AgentIdentifier, Capabilities>,
    pub owned: HashSet<SessionIdentifier>,
    pub queues: HashMap<SessionIdentifier, Vec<Prompt>>,
    pub awaited: Vec<Action>,
    pub cancelling: HashSet<SessionIdentifier>,
    pub failure: Option<ActingFailure>,
    pub minted_action_count: u64,
}

impl ActingState {
    pub fn capabilities_of(&self, agent_identifier: &AgentIdentifier) -> Capabilities {
        self.capabilities
            .get(agent_identifier)
            .copied()
            .unwrap_or_default()
    }

    pub fn is_owned(&self, session_identifier: &SessionIdentifier) -> bool {
        self.owned.contains(session_identifier)
    }

    pub fn is_prompting(&self, session_identifier: &SessionIdentifier) -> bool {
        self.awaited.iter().any(|action| {
            matches!(
                &action.request,
                ActionRequest::Prompt { session_identifier: prompted, .. }
                    if prompted == session_identifier
            )
        })
    }

    pub fn queued(&self, session_identifier: &SessionIdentifier) -> &[Prompt] {
        self.queues
            .get(session_identifier)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}
