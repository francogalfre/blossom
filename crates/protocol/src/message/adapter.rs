use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{AdapterNotification, AdapterRequest};
use crate::envelope::{Notification, Request, Response};
use crate::initialize::InitializeResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum AdapterMessage {
    Request(Request<AdapterRequest>),
    Response(Response<InitializeResult>),
    Notification(Notification<AdapterNotification>),
}
