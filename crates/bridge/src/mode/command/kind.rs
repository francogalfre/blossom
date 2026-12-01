use blossom_application::mode;

#[derive(uniffi::Enum)]
pub enum CommandGroupKind {
    WaitingForYou,
    Sessions,
    Blossom,
}

impl From<mode::CommandGroupKind> for CommandGroupKind {
    fn from(kind: mode::CommandGroupKind) -> Self {
        match kind {
            mode::CommandGroupKind::WaitingForYou => Self::WaitingForYou,
            mode::CommandGroupKind::Sessions => Self::Sessions,
            mode::CommandGroupKind::Blossom => Self::Blossom,
        }
    }
}
