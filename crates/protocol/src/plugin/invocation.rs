use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::COMMAND_IDENTIFIER_PATTERN;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommandInvocation {
    #[serde(rename = "commandId")]
    #[schemars(regex(pattern = COMMAND_IDENTIFIER_PATTERN))]
    pub command_identifier: String,
}
