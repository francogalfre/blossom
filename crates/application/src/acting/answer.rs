use blossom_domain::session::SessionIdentifier;

use super::Refusal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionAnswer {
    Started(SessionIdentifier),
    Ended,
    Closed,
    Refused(Refusal),
}
