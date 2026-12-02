use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::limits::LATEST_MOMENT;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Alarm {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(max = LATEST_MOMENT))]
    pub at: Option<u64>,
}
