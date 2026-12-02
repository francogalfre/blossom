mod kind;

pub use kind::PermissionOptionKind;

use crate::request::OptionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionOption {
    pub identifier: OptionIdentifier,
    pub name: String,
    pub kind: PermissionOptionKind,
    pub takes_note: bool,
}
