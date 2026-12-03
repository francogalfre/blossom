use std::collections::{HashMap, HashSet};

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use super::limits::MOST_QUEUED_PROMPTS;
use super::{ActingFailure, Action, ActionRequest, Capabilities, Folder, Prompt};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActingState {
    pub capabilities: HashMap<AgentIdentifier, Capabilities>,
    pub owned: HashMap<SessionIdentifier, Folder>,
    pub folders: Vec<Folder>,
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
        self.owned.contains_key(session_identifier)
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

    pub fn has_room_in_the_queue_of(&self, session_identifier: &SessionIdentifier) -> bool {
        self.queued(session_identifier).len() < MOST_QUEUED_PROMPTS
    }

    pub fn failure_of(&self, session_identifier: &SessionIdentifier) -> Option<&ActingFailure> {
        self.failure
            .as_ref()
            .filter(|failure| match &failure.request {
                ActionRequest::Prompt {
                    session_identifier: failed,
                    ..
                }
                | ActionRequest::Close(failed) => failed == session_identifier,
                ActionRequest::Start { .. } => false,
            })
    }
}
