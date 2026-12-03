use blossom_application::keys;
use blossom_domain::request;

use super::question::QuestionOption;
use crate::keys::AnswerKey;

#[derive(uniffi::Record)]
pub struct AskedQuestion {
    pub text: String,
    pub options: Vec<QuestionOption>,
    pub typing_key: Option<AnswerKey>,
}

impl From<&request::Question> for AskedQuestion {
    fn from(question: &request::Question) -> Self {
        Self {
            text: question.text().to_owned(),
            options: question
                .options()
                .iter()
                .enumerate()
                .map(|(index, option)| QuestionOption::of(option, index))
                .collect(),
            typing_key: question
                .takes_text()
                .then(|| keys::AnswerKey::of_question_option(question.options().len()))
                .flatten()
                .map(AnswerKey::from),
        }
    }
}
