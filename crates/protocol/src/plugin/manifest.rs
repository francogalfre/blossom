use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::MAXIMUM_TEXT_LENGTH;
use super::version::CONTRACT_VERSION;
use super::{Contributions, Permissions};
use crate::logo::{self, Logo};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginManifest {
    #[schemars(range(min = CONTRACT_VERSION, max = CONTRACT_VERSION))]
    pub contract_version: u32,
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub display_name: String,
    #[serde(
        default,
        deserialize_with = "logo::readable",
        skip_serializing_if = "Option::is_none"
    )]
    pub logo: Option<Logo>,
    #[serde(default)]
    pub contributions: Contributions,
    #[serde(default)]
    pub permissions: Permissions,
}
