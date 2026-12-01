use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::MAXIMUM_ITEM_COUNT;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FilesPermission {
    #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
    pub paths: Vec<String>,
}
