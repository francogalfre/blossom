use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FolderPermission;
use super::limits::MAXIMUM_ITEM_COUNT;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FilesPermission {
    #[serde(default)]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub folders: Vec<FolderPermission>,
}
