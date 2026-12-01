use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::MAXIMUM_INDICATOR_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Indicator {
    #[schemars(length(min = 1, max = MAXIMUM_INDICATOR_LENGTH))]
    pub label: String,
    #[schemars(length(min = 1, max = MAXIMUM_INDICATOR_LENGTH))]
    pub value: String,
}
