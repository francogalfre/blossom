use blossom_application::mode;

use super::peek::SessionRow;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct SessionDetail {
    pub agent: Tile,
    pub row: SessionRow,
    pub can_be_dismissed: bool,
}

impl From<mode::SessionDetail> for SessionDetail {
    fn from(detail: mode::SessionDetail) -> Self {
        Self {
            agent: detail.agent.into(),
            row: detail.row.into(),
            can_be_dismissed: detail.can_be_dismissed,
        }
    }
}
