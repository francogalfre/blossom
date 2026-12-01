use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::elicitation::ElicitationRequest;
use crate::permission::PermissionRequest;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", content = "params")]
pub enum AdapterRequest {
    #[serde(rename = "session/request_permission")]
    RequestPermission(PermissionRequest),
    #[serde(rename = "elicitation/create")]
    CreateElicitation(ElicitationRequest),
}
