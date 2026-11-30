use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::AdapterManifest;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    pub protocol_version: u32,
    pub manifest: AdapterManifest,
}
