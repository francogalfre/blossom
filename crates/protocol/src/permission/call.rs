use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolCall {
    #[serde(rename = "toolCallId")]
    pub tool_call_identifier: String,
    pub title: String,
}
