use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::limits::LATEST_MOMENT;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Timer {
    Until(#[schemars(range(max = LATEST_MOMENT))] u64),
    Since(#[schemars(range(max = LATEST_MOMENT))] u64),
}
