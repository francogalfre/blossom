use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::ContentBlock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PromptParameters {
    #[serde(rename = "sessionId")]
    pub session_identifier: String,
    pub prompt: Vec<ContentBlock>,
}
