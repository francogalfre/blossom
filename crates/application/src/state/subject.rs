use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboxSubject {
    Request(RequestIdentifier),
    Session(SessionIdentifier),
}
