use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LimitsParameters {
    #[serde(rename = "agentId")]
    pub agent_identifier: String,
}
