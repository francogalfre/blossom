use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Contributions;
use super::limits::MAXIMUM_TEXT_LENGTH;
use crate::logo::{self, Logo};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginManifest {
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
}
