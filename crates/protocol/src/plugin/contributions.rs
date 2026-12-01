use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Command;
use super::limits::MAXIMUM_ITEM_COUNT;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Contributions {
    #[serde(default, rename = "indicator")]
    pub has_indicator: bool,
    #[serde(default)]
    #[schemars(length(max = MAXIMUM_ITEM_COUNT))]
    pub commands: Vec<Command>,
    #[serde(default, rename = "panel")]
    pub has_panel: bool,
}
