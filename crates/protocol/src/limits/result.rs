use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::LimitWindow;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LimitsResult {
    Read { windows: Vec<LimitWindow> },
    Unavailable,
    Failed,
}
