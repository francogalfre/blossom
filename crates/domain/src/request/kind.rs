use super::{PermissionRequest, QuestionRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestKind {
    Permission(PermissionRequest),
    Question(QuestionRequest),
}
