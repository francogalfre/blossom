mod content;
mod description;
mod identifier;
mod kind;
mod option;
mod permission;
mod question;
mod typed;

pub use content::{
    BlockKind, ChangedLine, ContentBody, Difference, FileChange, ItemMarker, LONGEST_CONTENT_LINE,
    MOST_CONTENT_CHARACTERS, MOST_CONTENT_LINES, PlanBlock, RequestContent, Span, SpanStyle,
    blocks_of,
};
pub use description::{Description, DescriptionPart, PartKind};
pub use identifier::RequestIdentifier;
pub use kind::RequestKind;
pub use option::{MOST_OPTIONS, OptionIdentifier};
pub use permission::{PermissionOption, PermissionOptionKind, PermissionRequest};
pub use question::{Answer, MOST_QUESTIONS, Question, QuestionOption, QuestionRequest};
pub use typed::{MOST_TYPED_BYTES, can_be_sent};

use crate::session::SessionIdentifier;
use crate::time::EpochMilliseconds;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub identifier: RequestIdentifier,
    pub session_identifier: SessionIdentifier,
    pub kind: RequestKind,
    pub asked_at: EpochMilliseconds,
}

impl Request {
    pub fn permission_option(
        &self,
        option_identifier: &OptionIdentifier,
    ) -> Option<&PermissionOption> {
        match &self.kind {
            RequestKind::Permission(permission) => permission.option(option_identifier),
            RequestKind::Question(_) => None,
        }
    }

    pub fn can_be_answered_with(&self, option_identifier: &OptionIdentifier) -> bool {
        match &self.kind {
            RequestKind::Permission(permission) => permission
                .option(option_identifier)
                .is_some_and(|option| permission.can_be_chosen(option)),
            RequestKind::Question(question) => question.offers(option_identifier),
        }
    }

    pub fn can_be_answered_with_a_note(
        &self,
        option_identifier: &OptionIdentifier,
        note: &str,
    ) -> bool {
        self.can_be_answered_with(option_identifier)
            && self
                .permission_option(option_identifier)
                .is_some_and(|option| option.takes_note)
            && typed::can_be_sent(note)
    }

    pub fn can_be_answered_by(&self, answers: &[Answer]) -> bool {
        match &self.kind {
            RequestKind::Permission(_) => false,
            RequestKind::Question(question) => question.accepts(answers),
        }
    }

    pub fn without_content(self) -> Self {
        match self.kind {
            RequestKind::Permission(permission) => Self {
                kind: RequestKind::Permission(PermissionRequest {
                    content: None,
                    ..permission
                }),
                ..self
            },
            RequestKind::Question(_) => self,
        }
    }
}
