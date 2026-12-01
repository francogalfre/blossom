use super::{PermissionRequest, QuestionRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestKind {
    Permission(PermissionRequest),
    Question(QuestionRequest),
}

impl RequestKind {
    pub fn description(&self) -> String {
        match self {
            Self::Permission(permission) => permission.description.text(),
            Self::Question(question) => question.question().to_owned(),
        }
    }
}
