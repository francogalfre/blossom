use std::time::Duration;

use blossom_domain::session::SessionIdentifier;

use super::SessionDetail;
use crate::acting::changes::{can_interrupt, can_reply};
use crate::acting::{ActionRequest, Refusal};
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownReply {
    pub detail: SessionDetail,
    pub is_working: bool,
    pub worked: Option<Duration>,
    pub can_reply: bool,
    pub can_interrupt: bool,
    pub queued: Vec<String>,
    pub has_room_in_the_queue: bool,
    pub failure: Option<Refusal>,
    pub failed_prompt: Option<String>,
}

impl ShownReply {
    pub fn project(state: &NotchState, session_identifier: &SessionIdentifier) -> Option<Self> {
        let session = state.session(session_identifier)?;
        let is_working =
            !session.status.is_finished() || state.acting.is_prompting(session_identifier);
        let failure = state.acting.failure_of(session_identifier);

        Some(Self {
            detail: SessionDetail::project(state, session_identifier)?,
            is_working,
            worked: (!is_working && session.since.0 > session.turn_began.0)
                .then(|| Duration::from_millis(session.since.0 - session.turn_began.0)),
            can_reply: can_reply(state, session_identifier),
            can_interrupt: can_interrupt(state, session_identifier),
            queued: state
                .acting
                .queued(session_identifier)
                .iter()
                .map(|prompt| prompt.text().to_owned())
                .collect(),
            has_room_in_the_queue: state.acting.has_room_in_the_queue_of(session_identifier),
            failure: failure.map(|failure| failure.refusal),
            failed_prompt: failure.and_then(|failure| match &failure.request {
                ActionRequest::Prompt { prompt, .. } => Some(prompt.text().to_owned()),
                ActionRequest::Start { .. } | ActionRequest::Close(_) => None,
            }),
        })
    }
}
