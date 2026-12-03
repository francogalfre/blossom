use blossom_application::mode;

use super::detail::SessionDetail;
use crate::acting::ActingRefusal;

#[derive(uniffi::Record)]
pub struct ShownReply {
    pub detail: SessionDetail,
    pub is_working: bool,
    pub worked_seconds: Option<u64>,
    pub can_reply: bool,
    pub can_interrupt: bool,
    pub queued: Vec<String>,
    pub has_room_in_the_queue: bool,
    pub failure: Option<ActingRefusal>,
    pub failed_prompt: Option<String>,
}

impl From<mode::ShownReply> for ShownReply {
    fn from(reply: mode::ShownReply) -> Self {
        Self {
            detail: reply.detail.into(),
            is_working: reply.is_working,
            worked_seconds: reply.worked.map(|worked| worked.as_secs()),
            can_reply: reply.can_reply,
            can_interrupt: reply.can_interrupt,
            queued: reply.queued,
            has_room_in_the_queue: reply.has_room_in_the_queue,
            failure: reply.failure.map(ActingRefusal::from),
            failed_prompt: reply.failed_prompt,
        }
    }
}
