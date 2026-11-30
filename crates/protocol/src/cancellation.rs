use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RequestCancellation {
    #[serde(rename = "requestId")]
    pub request_identifier: u64,
}
