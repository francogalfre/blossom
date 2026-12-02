use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::acting::SessionTarget;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", content = "params")]
pub enum HostNotification {
    #[serde(rename = "session/cancel")]
    Cancel(SessionTarget),
}
