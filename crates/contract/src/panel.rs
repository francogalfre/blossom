use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Block;
use blossom_protocol::plugin::{MAXIMUM_ITEM_COUNT, MAXIMUM_TEXT_LENGTH};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Panel {
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub subtitle: Option<String>,
    #[serde(default)]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub blocks: Vec<Block>,
}
