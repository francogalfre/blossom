use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::JsonRpcVersion;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Notification<Call> {
    pub jsonrpc: JsonRpcVersion,
    #[serde(flatten)]
    pub call: Call,
}
