mod identifier;
mod kind;
mod subject;

pub use identifier::ToastIdentifier;
pub use kind::ToastKind;
pub use subject::ToastSubject;

use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub identifier: ToastIdentifier,
    pub arrival: ToastIdentifier,
    pub subject: ToastSubject,
    pub kind: ToastKind,
    pub worked: Option<Duration>,
}
