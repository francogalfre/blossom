use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Progress;
use super::limits::MAXIMUM_TEXT_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Meter {
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
}
