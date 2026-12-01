use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FolderEntry;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FolderContent {
    pub entries: Vec<FolderEntry>,
}
