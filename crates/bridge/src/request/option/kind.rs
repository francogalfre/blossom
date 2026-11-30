use blossom_domain::request;

#[derive(uniffi::Enum)]
pub enum PermissionOptionKind {
    AllowOnce,
    AllowAlways,
    RejectOnce,
    RejectAlways,
}

impl From<request::PermissionOptionKind> for PermissionOptionKind {
    fn from(kind: request::PermissionOptionKind) -> Self {
        match kind {
            request::PermissionOptionKind::AllowOnce => Self::AllowOnce,
            request::PermissionOptionKind::AllowAlways => Self::AllowAlways,
            request::PermissionOptionKind::RejectOnce => Self::RejectOnce,
            request::PermissionOptionKind::RejectAlways => Self::RejectAlways,
        }
    }
}
