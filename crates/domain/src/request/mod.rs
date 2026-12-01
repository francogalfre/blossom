mod identifier;
mod kind;
mod permission;
mod question;

pub use identifier::RequestIdentifier;
pub use kind::RequestKind;
pub use permission::{
    PermissionOption, PermissionOptionIdentifier, PermissionOptionKind, PermissionRequest,
};
pub use question::QuestionRequest;

use crate::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub identifier: RequestIdentifier,
    pub session_identifier: SessionIdentifier,
    pub kind: RequestKind,
}

impl Request {
    pub fn option(
        &self,
        option_identifier: &PermissionOptionIdentifier,
    ) -> Option<&PermissionOption> {
        match &self.kind {
            RequestKind::Permission(permission) => permission.option(option_identifier),
            RequestKind::Question(_) => None,
        }
    }

    pub fn offers(&self, option_identifier: &PermissionOptionIdentifier) -> bool {
        self.option(option_identifier).is_some()
    }
}
