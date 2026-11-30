use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::initialize::InitializeParameters;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", content = "params")]
pub enum HostRequest {
    #[serde(rename = "initialize")]
    Initialize(InitializeParameters),
}
