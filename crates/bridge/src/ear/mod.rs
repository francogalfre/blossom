mod badge;
mod color;
mod tile;

pub use badge::Badge;
pub use color::TileColor;
pub use tile::Tile;

use blossom_application::state;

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
