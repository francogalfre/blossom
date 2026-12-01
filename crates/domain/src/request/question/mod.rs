mod option;

pub use option::QuestionOption;

use super::OptionIdentifier;
use crate::text::{hides_or_reorders, is_blank, is_drawn};

pub const MOST_OPTIONS: usize = 4;
const LONGEST_OPTION_IDENTIFIER: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRequest {
    question: String,
    options: Vec<QuestionOption>,
}

impl QuestionRequest {
    pub fn new(question: String, options: Vec<QuestionOption>) -> Option<Self> {
        let can_be_answered = !is_blank(&question)
            && (1..=MOST_OPTIONS).contains(&options.len())
            && options.iter().all(QuestionOption::can_be_told_apart)
            && options.iter().enumerate().all(|(position, option)| {
                options[..position]
                    .iter()
                    .all(|earlier| !earlier.is_confused_with(option))
            });
        can_be_answered.then_some(Self { question, options })
    }

    pub fn question(&self) -> &str {
        &self.question
    }

    pub fn options(&self) -> &[QuestionOption] {
        &self.options
    }

    pub fn offers(&self, option_identifier: &OptionIdentifier) -> bool {
        self.options
            .iter()
            .any(|option| &option.identifier == option_identifier)
    }
}

impl QuestionOption {
    fn can_be_told_apart(&self) -> bool {
        let identifier_length = self.identifier.0.chars().count();
        (1..=LONGEST_OPTION_IDENTIFIER).contains(&identifier_length) && !is_blank(&self.name)
    }

    fn is_confused_with(&self, other: &Self) -> bool {
        self.identifier == other.identifier || drawn(&self.name).eq(drawn(&other.name))
    }
}

fn drawn(name: &str) -> impl Iterator<Item = char> + '_ {
    name.chars().filter(|character| {
        is_drawn(*character)
            && !hides_or_reorders(*character)
            && !character.is_whitespace()
            && !character.is_control()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_with_one_to_four_options_can_be_answered() {
        for count in 1..=4 {
            assert!(question_with(numbered(count)).is_some(), "{count} options");
        }
    }

    #[test]
    fn a_question_without_options_or_with_more_than_four_cannot_be_answered() {
        assert_eq!(question_with(Vec::new()), None);
        assert_eq!(question_with(numbered(5)), None);
    }

    #[test]
    fn a_blank_question_cannot_be_answered() {
        assert_eq!(
            QuestionRequest::new(" \u{200B}\u{2800}".to_owned(), numbered(2)),
            None
        );
    }

    #[test]
    fn two_options_with_the_same_name_cannot_be_told_apart() {
        assert_eq!(
            question_with(vec![option("first", "SQLite"), option("second", "SQLite")]),
            None
        );
    }

    #[test]
    fn two_names_that_draw_the_same_cannot_be_told_apart() {
        for look_alike in [
            "Postgres\u{2800}",
            "Post\u{200D}gres",
            "Postgres\u{FE0F}",
            "Post gres",
        ] {
            assert_eq!(
                question_with(vec![
                    option("first", "Postgres"),
                    option("second", look_alike)
                ]),
                None,
                "{look_alike:?}"
            );
        }
    }

    #[test]
    fn two_options_with_the_same_identifier_cannot_be_told_apart() {
        assert_eq!(
            question_with(vec![option("same", "Postgres"), option("same", "SQLite")]),
            None
        );
    }

    #[test]
    fn an_option_with_a_blank_name_or_an_unfit_identifier_cannot_be_chosen() {
        assert_eq!(question_with(vec![option("first", " ")]), None);
        assert_eq!(question_with(vec![option("", "Postgres")]), None);
        assert_eq!(
            question_with(vec![option(&"x".repeat(129), "Postgres")]),
            None
        );
        assert!(question_with(vec![option(&"x".repeat(128), "Postgres")]).is_some());
    }

    #[test]
    fn a_question_offers_only_its_own_options() {
        let question = question_with(numbered(3)).expect("three options can be answered");

        assert!(question.offers(&OptionIdentifier("2".to_owned())));
        assert!(!question.offers(&OptionIdentifier("4".to_owned())));
    }

    fn question_with(options: Vec<QuestionOption>) -> Option<QuestionRequest> {
        QuestionRequest::new("Which database should I use?".to_owned(), options)
    }

    fn numbered(count: usize) -> Vec<QuestionOption> {
        (1..=count)
            .map(|number| option(&number.to_string(), &format!("Option {number}")))
            .collect()
    }

    fn option(identifier: &str, name: &str) -> QuestionOption {
        QuestionOption {
            identifier: OptionIdentifier(identifier.to_owned()),
            name: name.to_owned(),
        }
    }
}
