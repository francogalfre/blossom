mod description;
mod identifier;
mod kind;
mod option;
mod permission;
mod question;

pub use description::{Description, DescriptionPart, PartKind};
pub use identifier::RequestIdentifier;
pub use kind::RequestKind;
pub use option::{MOST_OPTIONS, OptionIdentifier};
pub use permission::{PermissionOption, PermissionOptionKind, PermissionRequest};
pub use question::{QuestionOption, QuestionRequest};

use crate::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub identifier: RequestIdentifier,
    pub session_identifier: SessionIdentifier,
    pub kind: RequestKind,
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
}
