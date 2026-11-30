mod option;

use blossom_application::state;
use option::PermissionOption;

use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct PendingRequest {
    pub identifier: String,
    pub agent: Tile,
    pub description: String,
    pub options: Vec<PermissionOption>,
}

impl From<state::PendingRequest> for PendingRequest {
    fn from(request: state::PendingRequest) -> Self {
        Self {
            identifier: request.identifier.0,
            agent: request.agent.into(),
            description: request.description,
            options: request
                .options
                .into_iter()
                .map(PermissionOption::from)
                .collect(),
        }
    }
}
