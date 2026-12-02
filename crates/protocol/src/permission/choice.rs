use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::PermissionOptionKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PermissionOption {
    #[serde(rename = "optionId")]
    pub option_identifier: String,
    pub name: String,
    pub kind: PermissionOptionKind,
    #[serde(
        rename = "takesNote",
        default,
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub takes_note: bool,
}
