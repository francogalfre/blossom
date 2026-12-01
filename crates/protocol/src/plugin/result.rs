use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Panel;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommandResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel: Option<Panel>,
}
