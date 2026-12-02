use crate::request::OptionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Chosen(OptionIdentifier),
    Typed(String),
}
