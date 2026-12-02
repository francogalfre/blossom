use blossom_application::connection;

use super::HooksFault;

#[derive(uniffi::Enum)]
pub enum Hooks {
    Unknown,
    NotNeeded,
    Absent,
    Complete,
    Partial,
    Outdated,
    LeftAlone { fault: HooksFault },
}

impl From<connection::Hooks> for Hooks {
    fn from(hooks: connection::Hooks) -> Self {
        match hooks {
            connection::Hooks::Unknown => Self::Unknown,
            connection::Hooks::NotNeeded => Self::NotNeeded,
            connection::Hooks::Absent => Self::Absent,
            connection::Hooks::Complete => Self::Complete,
            connection::Hooks::Partial => Self::Partial,
            connection::Hooks::Outdated => Self::Outdated,
            connection::Hooks::LeftAlone(fault) => Self::LeftAlone {
                fault: fault.into(),
            },
        }
    }
}
