use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::AgentManifest;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdapterManifest {
    pub display_name: String,
    pub agents: Vec<AgentManifest>,
}
