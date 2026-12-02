use blossom_application::keys::AnswerKey;
use blossom_domain::request;

use super::asked::AskedQuestion;
use super::content::RequestContent;
use super::description::RequestDescription;
use super::option::PermissionOption;
use super::question::QuestionOption;

#[derive(uniffi::Enum)]
pub enum RequestKind {
    Permission {
        description: RequestDescription,
        options: Vec<PermissionOption>,
        content: Option<RequestContent>,
    },
    Question {
        options: Vec<QuestionOption>,
        questions: Vec<AskedQuestion>,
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
                content: permission.content.clone().map(RequestContent::from),
            },
            request::RequestKind::Question(question) => Self::Question {
                options: question
                    .single_choice()
                    .map(request::Question::options)
                    .unwrap_or_default()
                    .iter()
                    .enumerate()
                    .map(|(index, option)| QuestionOption::of(option, index))
                    .collect(),
                questions: question
                    .questions()
                    .iter()
                    .map(AskedQuestion::from)
                    .collect(),
            },
        }
    }
}
