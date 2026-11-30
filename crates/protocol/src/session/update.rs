use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::SessionChange;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionUpdate {
    #[serde(rename = "sessionId")]
    pub session_identifier: String,
    pub update: SessionChange,
}
