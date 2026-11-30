use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IdentityColors {
    #[schemars(regex(pattern = "^#[0-9a-fA-F]{6}$"))]
    pub background: String,
    #[schemars(regex(pattern = "^#[0-9a-fA-F]{6}$"))]
    pub foreground: String,
}
