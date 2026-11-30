use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionStarted {
    #[serde(rename = "sessionId")]
    pub session_identifier: String,
    #[serde(rename = "agentId")]
    pub agent_identifier: String,
}
