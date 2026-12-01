use blossom_application::mode;

use crate::plugin::PluginTile;

#[derive(uniffi::Enum)]
pub enum CommandGroupKind {
    WaitingForYou,
    Plugin { tile: PluginTile },
    Sessions,
    Blossom,
}

impl From<mode::CommandGroupKind> for CommandGroupKind {
    fn from(kind: mode::CommandGroupKind) -> Self {
        match kind {
            mode::CommandGroupKind::WaitingForYou => Self::WaitingForYou,
            mode::CommandGroupKind::Plugin(description) => Self::Plugin {
                tile: PluginTile::from(&*description),
            },
            mode::CommandGroupKind::Sessions => Self::Sessions,
            mode::CommandGroupKind::Blossom => Self::Blossom,
        }
    }
}
