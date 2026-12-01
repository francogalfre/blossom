use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NetworkRequest {
    pub url: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}
