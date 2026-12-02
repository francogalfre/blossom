mod answer;
mod asked;
mod option;

pub use answer::Answer;
pub use asked::Question;
pub use option::QuestionOption;

use super::OptionIdentifier;
use crate::text::is_blank;

pub const MOST_QUESTIONS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRequest {
    message: String,
    questions: Vec<Question>,
}

impl QuestionRequest {
    pub fn new(message: String, questions: Vec<Question>) -> Option<Self> {
        let can_be_asked = !is_blank(&message) && (1..=MOST_QUESTIONS).contains(&questions.len());
        can_be_asked.then_some(Self { message, questions })
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn questions(&self) -> &[Question] {
        &self.questions
    }

    pub fn single_choice(&self) -> Option<&Question> {
        match self.questions.as_slice() {
            [question] if !question.options().is_empty() => Some(question),
            _ => None,
        }
    }

    pub fn offers(&self, option_identifier: &OptionIdentifier) -> bool {
        self.single_choice()
            .is_some_and(|question| question.offers(option_identifier))
    }

    pub fn accepts(&self, answers: &[Answer]) -> bool {
        answers.len() == self.questions.len()
            && self
                .questions
                .iter()
                .zip(answers)
                .all(|(question, answer)| question.accepts(answer))
    }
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
    fn a_question_without_options_that_takes_text_can_be_answered_by_typing() {
        let question = Question::new(
            "What should the table be called?".to_owned(),
            Vec::new(),
            true,
        )
        .expect("a question that takes text needs no option");

        assert!(question.accepts(&Answer::Typed("users".to_owned())));
        assert!(!question.accepts(&Answer::Typed(" ".to_owned())));
        assert!(!question.accepts(&Answer::Chosen(OptionIdentifier("1".to_owned()))));
    }

    #[test]
    fn a_question_that_does_not_take_text_is_not_answered_by_typing() {
        let question = question_with(numbered(2)).expect("two options");

        assert!(!question.accepts(&Answer::Typed("Neither".to_owned())));
        assert!(question.accepts(&Answer::Chosen(OptionIdentifier("2".to_owned()))));
    }

    #[test]
    fn a_blank_question_cannot_be_answered() {
        assert_eq!(
            Question::new(" \u{200B}\u{2800}".to_owned(), numbered(2), false),
            None
        );
        assert_eq!(QuestionRequest::new(" ".to_owned(), vec![asked()]), None);
    }

    #[test]
    fn a_request_asks_one_to_four_questions() {
        for count in 1..=4 {
            assert!(request_of(count).is_some(), "{count} questions");
        }
        assert_eq!(request_of(0), None);
        assert_eq!(request_of(5), None);
    }

    #[test]
    fn a_request_is_answered_by_one_answer_its_question_accepts_for_each_question() {
        let request = request_of(2).expect("two questions");
        let first = Answer::Chosen(OptionIdentifier("1".to_owned()));
        let typed = Answer::Typed("Neither".to_owned());

        assert!(request.accepts(&[first.clone(), first.clone()]));
        assert!(!request.accepts(std::slice::from_ref(&first)));
        assert!(!request.accepts(&[first.clone(), typed]));
        assert!(!request.offers(&OptionIdentifier("1".to_owned())));
        assert!(
            request_of(1)
                .unwrap()
                .offers(&OptionIdentifier("1".to_owned()))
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

    fn request_of(count: usize) -> Option<QuestionRequest> {
        QuestionRequest::new("Two things".to_owned(), vec![asked(); count])
    }

    fn asked() -> Question {
        question_with(numbered(2)).expect("two options")
    }

    fn question_with(options: Vec<QuestionOption>) -> Option<Question> {
        Question::new("Which database should I use?".to_owned(), options, false)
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
