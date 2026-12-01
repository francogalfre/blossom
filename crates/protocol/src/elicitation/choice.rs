use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TitledChoice {
    #[serde(rename = "const")]
    pub value: String,
    pub title: String,
}
