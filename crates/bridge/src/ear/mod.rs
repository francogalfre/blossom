mod badge;

pub use badge::Badge;
use blossom_application::state;

use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Ear {
    pub tiles: Vec<Tile>,
    pub overflow_count: u32,
    pub badge: Option<Badge>,
}

impl From<state::Ear> for Ear {
    fn from(ear: state::Ear) -> Self {
        Self {
            tiles: ear.tiles.into_iter().map(Tile::from).collect(),
            overflow_count: u32::try_from(ear.overflow_count).unwrap_or(u32::MAX),
            badge: Badge::for_priority(ear.priority),
        }
    }
}
