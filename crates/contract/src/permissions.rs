use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use blossom_protocol::plugin::{FilesPermission, MAXIMUM_ITEM_COUNT, NetworkPermission};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Permissions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<NetworkPermission>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<FilesPermission>,
    #[serde(default)]
    pub alerts: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub links: Vec<String>,
}
