mod kind;

use blossom_domain::request;
use kind::PermissionOptionKind;

#[derive(uniffi::Record)]
pub struct PermissionOption {
    pub identifier: String,
    pub name: String,
    pub kind: PermissionOptionKind,
}

impl From<request::PermissionOption> for PermissionOption {
    fn from(option: request::PermissionOption) -> Self {
        Self {
            identifier: option.identifier.0,
            name: option.name,
            kind: option.kind.into(),
        }
    }
}
