use blossom_application::mode;

use super::row::SessionRow;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct ProjectMember {
    pub agent: Tile,
    pub row: SessionRow,
}

impl From<mode::ProjectMember> for ProjectMember {
    fn from(member: mode::ProjectMember) -> Self {
        Self {
            agent: member.agent.into(),
            row: member.row.into(),
        }
    }
}
