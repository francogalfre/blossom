use blossom_domain::request::{PermissionOptionIdentifier, RequestIdentifier};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: RequestIdentifier,
        option_identifier: PermissionOptionIdentifier,
    },
}
