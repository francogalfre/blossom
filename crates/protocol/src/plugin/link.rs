use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::{LINK_PATTERN, MAXIMUM_LINK_LENGTH, MAXIMUM_TEXT_LENGTH};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Link {
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub label: String,
    #[schemars(length(max = MAXIMUM_LINK_LENGTH), regex(pattern = LINK_PATTERN))]
    pub url: String,
}
