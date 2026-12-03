use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::SessionChanges;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChangesResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changes: Option<SessionChanges>,
}
