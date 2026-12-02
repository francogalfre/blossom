use blossom_application::connection;

use super::{AgentConnection, IncludedAdapter};
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct AvailableAdapter {
    pub adapter: IncludedAdapter,
    pub tile: Tile,
    pub connection: AgentConnection,
    pub is_working: bool,
}

impl From<connection::AvailableAdapter> for AvailableAdapter {
    fn from(available: connection::AvailableAdapter) -> Self {
        Self {
            adapter: available.adapter.into(),
            tile: available.identity.into(),
            connection: available.connection.into(),
            is_working: available.is_working,
        }
    }
}
