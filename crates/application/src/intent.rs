use blossom_domain::request::{PermissionOptionIdentifier, RequestIdentifier};

use crate::preferences::PreferenceChange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: RequestIdentifier,
        option_identifier: PermissionOptionIdentifier,
    },
    ChangePreference(PreferenceChange),
}
