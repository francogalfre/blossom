use blossom_domain::address::WebAddress;
use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::{Changes, SessionIdentifier, Step};

use super::{SessionRow, ShownLimit};
use crate::acting::changes::can_reply;
use crate::jump::{AgentApplication, agent_application_of, can_jump_to_the_terminal_of};
use crate::state::{NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDetail {
    pub agent: AgentIdentity,
    pub row: SessionRow,
    pub can_be_dismissed: bool,
    pub web_address: Option<WebAddress>,
    pub can_jump_to_terminal: bool,
    pub agent_application: Option<AgentApplication>,
    pub context: Vec<String>,
    pub steps: Vec<Step>,
    pub output: Vec<String>,
    pub limits: Vec<ShownLimit>,
    pub can_reply: bool,
    pub worktree: Option<String>,
    pub changes: Option<Changes>,
}

impl SessionDetail {
    pub fn project(state: &NotchState, session_identifier: &SessionIdentifier) -> Option<Self> {
        let session = state.session(session_identifier)?;

        Some(Self {
            agent: state.agent_of(session)?.clone(),
            row: SessionRow::project(state, &PendingRequest::all(state), session),
            can_be_dismissed: state.can_be_dismissed(session),
            web_address: session.web_address.clone(),
            can_jump_to_terminal: can_jump_to_the_terminal_of(session),
            agent_application: agent_application_of(session),
            context: session.context.clone(),
            steps: session.steps.clone(),
            output: session.output.lines(),
            limits: ShownLimit::of(state, &session.agent_identifier),
            can_reply: can_reply(state, session_identifier),
            worktree: state
                .acting
                .owned
                .get(session_identifier)
                .and_then(|folder| state.worktrees.holding(folder))
                .map(|made| made.folder.path().to_owned()),
            changes: session.changes.clone(),
        })
    }
}
