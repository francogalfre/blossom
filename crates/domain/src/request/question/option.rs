use crate::request::OptionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionOption {
    pub identifier: OptionIdentifier,
    pub name: String,
}
