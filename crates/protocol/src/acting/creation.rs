use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Approval;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewSessionParameters {
    #[serde(rename = "agentId")]
    pub agent_identifier: String,
    #[serde(rename = "cwd")]
    pub folder: String,
    pub approval: Approval,
}
