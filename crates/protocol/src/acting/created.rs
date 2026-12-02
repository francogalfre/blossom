use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewSessionResult {
    #[serde(rename = "sessionId")]
    pub session_identifier: String,
}
