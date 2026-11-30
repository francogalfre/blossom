use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::PermissionOutcome;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PermissionResult {
    pub outcome: PermissionOutcome,
}
