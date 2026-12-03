use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::ChangedFile;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionChanges {
    pub files: Vec<ChangedFile>,
    #[serde(default)]
    pub unlisted: u64,
    pub added: u64,
    pub removed: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commits: Option<u64>,
}
