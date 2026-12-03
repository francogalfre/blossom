use blossom_domain::session::SessionIdentifier;
use blossom_domain::time::EpochMilliseconds;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangesRead {
    pub session_identifier: SessionIdentifier,
    pub since: EpochMilliseconds,
}
