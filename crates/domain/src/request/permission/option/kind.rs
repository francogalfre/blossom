#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionOptionKind {
    AllowOnce,
    AllowAlways,
    RejectOnce,
    RejectAlways,
}

impl PermissionOptionKind {
    pub fn is_approval(self) -> bool {
        matches!(self, Self::AllowOnce | Self::AllowAlways)
    }
}
