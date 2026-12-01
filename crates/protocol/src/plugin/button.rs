use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::MAXIMUM_TEXT_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Button {
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub label: String,
    #[serde(rename = "commandId")]
    pub command_identifier: String,
}
