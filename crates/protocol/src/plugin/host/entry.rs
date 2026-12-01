use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::EntryKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FolderEntry {
    pub name: String,
    pub kind: EntryKind,
    pub size: u64,
    pub modified_seconds: u64,
}
