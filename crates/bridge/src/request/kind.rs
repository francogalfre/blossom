use blossom_domain::request;

use super::option::PermissionOption;
use super::question::QuestionOption;

#[derive(uniffi::Enum)]
pub enum RequestKind {
    Permission { options: Vec<PermissionOption> },
    Question { options: Vec<QuestionOption> },
}

impl From<request::RequestKind> for RequestKind {
    fn from(kind: request::RequestKind) -> Self {
        match kind {
            request::RequestKind::Permission(permission) => Self::Permission {
                options: permission
                    .options
                    .into_iter()
                    .map(PermissionOption::from)
                    .collect(),
            },
            request::RequestKind::Question(question) => Self::Question {
                options: question
                    .options()
                    .iter()
                    .cloned()
                    .map(QuestionOption::from)
                    .collect(),
            },
        }
    }
}
