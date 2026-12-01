use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::MAXIMUM_TEXT_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Command {
    #[serde(rename = "commandId")]
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub command_identifier: String,
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub title: String,
}
