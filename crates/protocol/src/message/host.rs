use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::initialize::InitializeParameters;
use crate::limits::LimitsParameters;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", content = "params")]
pub enum HostRequest {
    #[serde(rename = "initialize")]
    Initialize(InitializeParameters),
    #[serde(rename = "limits/read")]
    ReadLimits(LimitsParameters),
}
