use blossom_domain::agent::AgentIdentity;

use super::TileColor;

#[derive(uniffi::Record)]
pub struct Tile {
    pub identifier: String,
    pub display_name: String,
    pub initials: String,
    pub background: TileColor,
    pub foreground: TileColor,
}

impl From<AgentIdentity> for Tile {
    fn from(agent: AgentIdentity) -> Self {
        Self {
            initials: agent.initials(),
            identifier: agent.identifier.0,
            display_name: agent.display_name,
            background: agent.appearance.background.into(),
            foreground: agent.appearance.foreground.into(),
        }
    }
}
