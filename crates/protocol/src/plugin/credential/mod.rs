mod kind;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use kind::CredentialKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CredentialPermission {
    pub host: String,
    pub kind: CredentialKind,
}
