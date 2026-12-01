use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::CredentialPermission;
use super::limits::MAXIMUM_ITEM_COUNT;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NetworkPermission {
    #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
    pub hosts: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub sends: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub credentials: Vec<CredentialPermission>,
    #[serde(
        default,
        rename = "sendsWithCredential",
        skip_serializing_if = "Vec::is_empty"
    )]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub sends_with_credential: Vec<String>,
}
