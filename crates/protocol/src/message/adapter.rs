use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{AdapterNotification, AdapterRequest};
use crate::envelope::{Notification, Request, Response};
use crate::initialize::InitializeResult;
use crate::limits::LimitsResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum AdapterMessage {
    Request(Request<AdapterRequest>),
    Response(Response<InitializeResult>),
    Limits(Response<LimitsResult>),
    Notification(Notification<AdapterNotification>),
}
