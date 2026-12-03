use blossom_application::mode;

use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct OfferedAgent {
    pub tile: Tile,
    pub is_chosen: bool,
}

impl From<mode::OfferedAgent> for OfferedAgent {
    fn from(offered: mode::OfferedAgent) -> Self {
        Self {
            tile: offered.agent.into(),
            is_chosen: offered.is_chosen,
        }
    }
}
