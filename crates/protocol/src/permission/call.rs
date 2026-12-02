use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::content::readable_content;
use super::{ToolCallContent, ToolKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolCall {
    #[serde(rename = "toolCallId")]
    pub tool_call_identifier: String,
    pub title: String,
    #[serde(
        default,
        deserialize_with = "readable_kind",
        skip_serializing_if = "Option::is_none"
    )]
    pub kind: Option<ToolKind>,
    #[serde(
        default,
        deserialize_with = "readable_content",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub content: Vec<ToolCallContent>,
}

fn readable_kind<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<Option<ToolKind>, Source::Error> {
    Ok(serde_json::from_value(Value::deserialize(deserializer)?).ok())
}
