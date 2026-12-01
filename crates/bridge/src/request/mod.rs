mod kind;
mod option;
mod question;

use blossom_application::state;
use kind::RequestKind;

use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct PendingRequest {
    pub identifier: String,
    pub agent: Tile,
    pub description: String,
    pub kind: RequestKind,
}

impl From<state::PendingRequest> for PendingRequest {
    fn from(request: state::PendingRequest) -> Self {
        Self {
            identifier: request.identifier.0,
            agent: request.agent.into(),
            description: request.kind.description().to_owned(),
            kind: request.kind.into(),
        }
    }
}
