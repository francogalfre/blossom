use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::JsonRpcVersion;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Response<Outcome> {
    pub jsonrpc: JsonRpcVersion,
    pub id: u64,
    pub result: Outcome,
}
