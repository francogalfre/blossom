use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::session::{SessionStarted, SessionUpdate};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", content = "params")]
pub enum AdapterNotification {
    #[serde(rename = "session/started")]
    SessionStarted(SessionStarted),
    #[serde(rename = "session/update")]
    SessionUpdate(SessionUpdate),
}
