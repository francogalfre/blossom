mod identifier;
mod kind;

pub use identifier::ToastIdentifier;
pub use kind::ToastKind;

use std::time::Duration;

use blossom_domain::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub identifier: ToastIdentifier,
    pub arrival: ToastIdentifier,
    pub session_identifier: SessionIdentifier,
    pub kind: ToastKind,
    pub worked: Option<Duration>,
}
