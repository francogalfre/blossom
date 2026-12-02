use blossom_domain::request;

use super::question::QuestionOption;

#[derive(uniffi::Record)]
pub struct AskedQuestion {
    pub text: String,
    pub options: Vec<QuestionOption>,
    pub takes_text: bool,
}

impl From<&request::Question> for AskedQuestion {
    fn from(question: &request::Question) -> Self {
        Self {
            text: question.text().to_owned(),
            options: question
                .options()
                .iter()
                .map(QuestionOption::without_key)
                .collect(),
            takes_text: question.takes_text(),
        }
    }
}
