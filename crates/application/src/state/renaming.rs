use blossom_domain::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renaming {
    pub session_identifier: SessionIdentifier,
    pub has_pointer_left: bool,
}
