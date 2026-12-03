mod answer;
mod asked;
mod content;
mod description;
mod kind;
mod option;
mod question;
mod source;
mod typed;

pub use answer::QuestionAnswer;
use blossom_application::state;
use kind::RequestKind;
use source::RequestSource;

use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct PendingRequest {
    pub identifier: String,
    pub agent: Tile,
    pub source: RequestSource,
    pub description: String,
    pub kind: RequestKind,
}

impl From<state::PendingRequest> for PendingRequest {
    fn from(request: state::PendingRequest) -> Self {
        Self {
            identifier: request.identifier.0,
            agent: request.agent.into(),
            source: request.source.into(),
            description: request.kind.description().to_owned(),
            kind: request.kind.into(),
        }
    }
}
