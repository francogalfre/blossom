use blossom_application::mode;

use crate::request::PendingRequest;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct ShownRequest {
    pub request: PendingRequest,
    pub position: u32,
    pub count: u32,
    pub next_agent: Option<Tile>,
    pub has_opened_by_itself: bool,
    pub returns_to_the_inbox: bool,
}

impl From<mode::ShownRequest> for ShownRequest {
    fn from(shown: mode::ShownRequest) -> Self {
        Self {
            request: shown.request.into(),
            position: u32::try_from(shown.position).unwrap_or(u32::MAX),
            count: u32::try_from(shown.count).unwrap_or(u32::MAX),
            next_agent: shown.next.map(|next| next.agent.into()),
            has_opened_by_itself: shown.has_opened_by_itself,
            returns_to_the_inbox: shown.returns_to_the_inbox,
        }
    }
}
