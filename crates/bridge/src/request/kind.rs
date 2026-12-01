use blossom_application::keys::AnswerKey;
use blossom_domain::request;

use super::description::RequestDescription;
use super::option::PermissionOption;
use super::question::QuestionOption;

#[derive(uniffi::Enum)]
pub enum RequestKind {
    Permission {
        description: RequestDescription,
        options: Vec<PermissionOption>,
    },
    Question {
        options: Vec<QuestionOption>,
    },
}

impl From<request::RequestKind> for RequestKind {
    fn from(kind: request::RequestKind) -> Self {
        match kind {
            request::RequestKind::Permission(permission) => Self::Permission {
                description: RequestDescription::from(&permission.description),
                options: permission
                    .options
                    .iter()
                    .zip(AnswerKey::of_permission(&permission))
                    .map(|(option, key)| {
                        PermissionOption::of(option, permission.can_be_chosen(option), key)
                    })
                    .collect(),
            },
            request::RequestKind::Question(question) => Self::Question {
                options: question
                    .options()
                    .iter()
                    .enumerate()
                    .map(|(index, option)| QuestionOption::of(option, index))
                    .collect(),
            },
        }
    }
}
