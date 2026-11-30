use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{PermissionOption, ToolCall};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequest {
    #[serde(rename = "sessionId")]
    pub session_identifier: String,
    pub tool_call: ToolCall,
    pub options: Vec<PermissionOption>,
}
