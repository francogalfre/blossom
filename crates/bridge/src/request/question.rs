use blossom_application::keys;
use blossom_domain::request;

use crate::keys::AnswerKey;

#[derive(uniffi::Record)]
pub struct QuestionOption {
    pub identifier: String,
    pub name: String,
    pub key: Option<AnswerKey>,
}

impl QuestionOption {
    pub fn of(option: &request::QuestionOption, index: usize) -> Self {
        Self {
            identifier: option.identifier.0.clone(),
            name: option.name.clone(),
            key: keys::AnswerKey::of_question_option(index).map(AnswerKey::from),
        }
    }
}
