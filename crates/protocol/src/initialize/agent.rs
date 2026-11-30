use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::IdentityColors;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AgentManifest {
    #[serde(rename = "agentId")]
    pub agent_identifier: String,
    pub display_name: String,
    pub colors: IdentityColors,
}
