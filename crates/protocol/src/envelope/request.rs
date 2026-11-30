use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::JsonRpcVersion;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Request<Call> {
    pub jsonrpc: JsonRpcVersion,
    pub id: u64,
    #[serde(flatten)]
    pub call: Call,
}
