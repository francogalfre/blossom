use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::limits::{FOLDER_NAME_PATTERN, MAXIMUM_SETTING_LENGTH, MAXIMUM_TEXT_LENGTH};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Setting {
    #[schemars(regex(pattern = FOLDER_NAME_PATTERN))]
    pub key: String,
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = MAXIMUM_TEXT_LENGTH))]
    pub help: Option<String>,
    #[serde(default)]
    #[schemars(length(max = MAXIMUM_SETTING_LENGTH))]
    pub default: String,
}
