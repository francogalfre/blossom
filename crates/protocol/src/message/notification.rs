use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::cancellation::RequestCancellation;
use crate::session::{SessionClosed, SessionStarted, SessionUpdate};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "method", content = "params")]
pub enum AdapterNotification {
    #[serde(rename = "session/started")]
    SessionStarted(SessionStarted),
    #[serde(rename = "session/update")]
    SessionUpdate(SessionUpdate),
    #[serde(rename = "session/closed")]
    SessionClosed(SessionClosed),
    #[serde(rename = "$/cancel_request")]
    CancelRequest(RequestCancellation),
}
