use blossom_domain::request::{Answer, OptionIdentifier};

#[derive(uniffi::Enum)]
pub enum QuestionAnswer {
    Chosen { option_identifier: String },
    Typed { text: String },
}

impl From<QuestionAnswer> for Answer {
    fn from(answer: QuestionAnswer) -> Self {
        match answer {
            QuestionAnswer::Chosen { option_identifier } => {
                Self::Chosen(OptionIdentifier(option_identifier))
            }
            QuestionAnswer::Typed { text } => Self::Typed(text),
        }
    }
}
