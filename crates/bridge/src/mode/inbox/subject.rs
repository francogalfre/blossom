use blossom_application::state;
use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::SessionIdentifier;

#[derive(uniffi::Enum)]
pub enum InboxSubject {
    Request { request_identifier: String },
    Session { session_identifier: String },
}

impl From<state::InboxSubject> for InboxSubject {
    fn from(subject: state::InboxSubject) -> Self {
        match subject {
            state::InboxSubject::Request(request_identifier) => Self::Request {
                request_identifier: request_identifier.0,
            },
            state::InboxSubject::Session(session_identifier) => Self::Session {
                session_identifier: session_identifier.0,
            },
        }
    }
}

impl From<InboxSubject> for state::InboxSubject {
    fn from(subject: InboxSubject) -> Self {
        match subject {
            InboxSubject::Request { request_identifier } => {
                Self::Request(RequestIdentifier(request_identifier))
            }
            InboxSubject::Session { session_identifier } => {
                Self::Session(SessionIdentifier(session_identifier))
            }
        }
    }
}
