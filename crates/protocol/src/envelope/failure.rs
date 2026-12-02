use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{JsonRpcVersion, ResponseError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Failure {
    pub jsonrpc: JsonRpcVersion,
    pub id: u64,
    pub error: ResponseError,
}
