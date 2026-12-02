use super::HooksFault;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hooks {
    Unknown,
    NotNeeded,
    Absent,
    Complete,
    Partial,
    Outdated,
    LeftAlone(HooksFault),
}

impl Hooks {
    pub fn are_present(self) -> bool {
        matches!(self, Self::Complete | Self::Partial | Self::Outdated)
    }
}
