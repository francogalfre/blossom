use blossom_application::mode;

use super::row::SessionRow;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct PeekGroup {
    pub agent: Tile,
    pub rows: Vec<SessionRow>,
}

impl From<mode::PeekGroup> for PeekGroup {
    fn from(group: mode::PeekGroup) -> Self {
        Self {
            agent: group.agent.into(),
            rows: group.rows.into_iter().map(SessionRow::from).collect(),
        }
    }
}
