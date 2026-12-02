use super::{Answer, QuestionOption};
use crate::request::OptionIdentifier;
use crate::request::option::can_be_offered;
use crate::request::typed::can_be_sent;
use crate::text::is_blank;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    text: String,
    options: Vec<QuestionOption>,
    takes_text: bool,
}

impl Question {
    pub fn new(text: String, options: Vec<QuestionOption>, takes_text: bool) -> Option<Self> {
        let named: Vec<_> = options
            .iter()
            .map(|option| (&option.identifier, option.name.as_str()))
            .collect();
        let can_be_answered = if options.is_empty() {
            takes_text
        } else {
            can_be_offered(&named)
        };
        (!is_blank(&text) && can_be_answered).then_some(Self {
            text,
            options,
            takes_text,
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn options(&self) -> &[QuestionOption] {
        &self.options
    }

    pub fn takes_text(&self) -> bool {
        self.takes_text
    }

    pub fn offers(&self, option_identifier: &OptionIdentifier) -> bool {
        self.options
            .iter()
            .any(|option| &option.identifier == option_identifier)
    }

    pub fn accepts(&self, answer: &Answer) -> bool {
        match answer {
            Answer::Chosen(option_identifier) => self.offers(option_identifier),
            Answer::Typed(text) => self.takes_text && can_be_sent(text),
        }
    }
}
