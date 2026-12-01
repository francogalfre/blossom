use super::{PermissionRequest, QuestionRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestKind {
    Permission(PermissionRequest),
    Question(QuestionRequest),
}

impl RequestKind {
    pub fn description(&self) -> &str {
        match self {
            Self::Permission(permission) => &permission.description,
            Self::Question(question) => question.question(),
        }
    }
}
