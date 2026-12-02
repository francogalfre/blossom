use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Number;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LimitWindow {
    pub bucket: String,
    pub used_percent: Number,
    pub window_minutes: u32,
    pub resets_at: u64,
}
