mod kind;

use blossom_domain::request;
use kind::PermissionOptionKind;

#[derive(uniffi::Record)]
pub struct PermissionOption {
    pub identifier: String,
    pub name: String,
    pub kind: PermissionOptionKind,
    pub can_be_chosen: bool,
}

impl PermissionOption {
    pub fn of(option: &request::PermissionOption, can_be_chosen: bool) -> Self {
        Self {
            identifier: option.identifier.0.clone(),
            name: option.name.clone(),
            kind: option.kind.into(),
            can_be_chosen,
        }
    }
}
