mod kind;

use blossom_application::keys;
use blossom_domain::request;
use kind::PermissionOptionKind;

use crate::keys::AnswerKey;

#[derive(uniffi::Record)]
pub struct PermissionOption {
    pub identifier: String,
    pub name: String,
    pub kind: PermissionOptionKind,
    pub is_approval: bool,
    pub can_be_chosen: bool,
    pub takes_note: bool,
    pub key: Option<AnswerKey>,
}

impl PermissionOption {
    pub fn of(
        option: &request::PermissionOption,
        can_be_chosen: bool,
        key: Option<keys::AnswerKey>,
    ) -> Self {
        Self {
            identifier: option.identifier.0.clone(),
            name: option.name.clone(),
            kind: option.kind.into(),
            is_approval: option.kind.is_approval(),
            can_be_chosen,
            takes_note: option.takes_note,
            key: key.map(AnswerKey::from),
        }
    }
}
