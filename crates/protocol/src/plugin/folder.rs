use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::{FOLDER_NAME_PATTERN, MAXIMUM_TEXT_LENGTH};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FolderPermission {
    #[schemars(regex(pattern = FOLDER_NAME_PATTERN))]
    pub name: String,
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub title: String,
}
