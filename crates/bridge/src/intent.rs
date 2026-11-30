use blossom_application::intent;
use blossom_domain::request::{PermissionOptionIdentifier, RequestIdentifier};

#[derive(uniffi::Enum)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: String,
        option_identifier: String,
    },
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
        }
    }
}
