use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::limits::MAXIMUM_INDICATOR_LENGTH;
use super::Timer;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Indicator {
    #[schemars(length(min = 1, max = MAXIMUM_INDICATOR_LENGTH))]
    pub label: String,
    #[schemars(length(min = 1, max = MAXIMUM_INDICATOR_LENGTH))]
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timer: Option<Timer>,
}
