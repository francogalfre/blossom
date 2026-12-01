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
    pub fn offers(&self, option_identifier: &PermissionOptionIdentifier) -> bool {
        match &self.kind {
            RequestKind::Permission(permission) => permission.offers(option_identifier),
            RequestKind::Question(_) => false,
        }
    }

    pub fn approves_with(&self, option_identifier: &PermissionOptionIdentifier) -> bool {
        match &self.kind {
            RequestKind::Permission(permission) => permission.approves_with(option_identifier),
            RequestKind::Question(_) => false,
        }
    }
}
