use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Timer;
use blossom_protocol::plugin::MAXIMUM_TEXT_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TimedRow {
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub subtitle: Option<String>,
    pub timer: Timer,
}
