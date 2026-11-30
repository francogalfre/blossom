mod identifier;
mod kind;
mod permission;
mod question;

pub use identifier::RequestIdentifier;
pub use kind::RequestKind;
pub use permission::PermissionRequest;
pub use question::QuestionRequest;

use crate::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub identifier: RequestIdentifier,
    pub session_identifier: SessionIdentifier,
    pub kind: RequestKind,
}
