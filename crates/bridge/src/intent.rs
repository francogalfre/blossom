use blossom_application::intent;
use blossom_domain::request::{PermissionOptionIdentifier, RequestIdentifier};
use blossom_domain::session::SessionIdentifier;

use crate::preferences::PreferenceChange;

#[derive(uniffi::Enum)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: String,
        option_identifier: String,
    },
    ChangePreference {
        change: PreferenceChange,
    },
    EngagePointer,
    ShowNextRequest {
        request_identifier: String,
    },
    PutOffRequest,
    RestPointer,
    MovePointerAway,
    OpenSession {
        session_identifier: String,
    },
    OpenSelectedSession,
    ShowSessions,
    OpenMenu,
    CloseMenu,
    DismissSession {
        session_identifier: String,
    },
    SelectNextSession,
    SelectPreviousSession,
}

impl From<Intent> for intent::Intent {
    fn from(intent: Intent) -> Self {
        match intent {
            Intent::DismissFinishedSessions => Self::DismissFinishedSessions,
            Intent::ResolveRequest {
                request_identifier,
                option_identifier,
            } => Self::ResolveRequest {
                request_identifier: RequestIdentifier(request_identifier),
                option_identifier: PermissionOptionIdentifier(option_identifier),
            },
            Intent::ChangePreference { change } => Self::ChangePreference(change.into()),
            Intent::EngagePointer => Self::EngagePointer,
            Intent::ShowNextRequest { request_identifier } => {
                Self::ShowNextRequest(RequestIdentifier(request_identifier))
            }
            Intent::PutOffRequest => Self::PutOffRequest,
            Intent::RestPointer => Self::RestPointer,
            Intent::MovePointerAway => Self::MovePointerAway,
            Intent::OpenSession { session_identifier } => {
                Self::OpenSession(SessionIdentifier(session_identifier))
            }
            Intent::OpenSelectedSession => Self::OpenSelectedSession,
            Intent::ShowSessions => Self::ShowSessions,
            Intent::OpenMenu => Self::OpenMenu,
            Intent::CloseMenu => Self::CloseMenu,
            Intent::DismissSession { session_identifier } => {
                Self::DismissSession(SessionIdentifier(session_identifier))
            }
            Intent::SelectNextSession => Self::SelectNextSession,
            Intent::SelectPreviousSession => Self::SelectPreviousSession,
        }
    }
}
