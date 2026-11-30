mod identifier;
mod kind;

pub use identifier::PermissionOptionIdentifier;
pub use kind::PermissionOptionKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionOption {
    pub identifier: PermissionOptionIdentifier,
    pub name: String,
    pub kind: PermissionOptionKind,
}
