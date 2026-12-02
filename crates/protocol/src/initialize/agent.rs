use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::IdentityColors;
use crate::acting::{self, AgentCapabilities};
use crate::limits::{self, LimitsSource};
use crate::logo::{self, Logo};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AgentManifest {
    #[serde(rename = "agentId")]
    pub agent_identifier: String,
    pub display_name: String,
    pub colors: IdentityColors,
    #[serde(
        default,
        deserialize_with = "logo::readable",
        skip_serializing_if = "Option::is_none"
    )]
    pub logo: Option<Logo>,
    #[serde(
        default,
        deserialize_with = "acting::readable",
        skip_serializing_if = "AgentCapabilities::is_none"
    )]
    pub capabilities: AgentCapabilities,
    #[serde(
        default,
        deserialize_with = "limits::readable",
        skip_serializing_if = "Option::is_none"
    )]
    pub limits: Option<LimitsSource>,
}
