mod status;

pub use status::StageStatus;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Stage {
    pub name: String,
    #[serde(deserialize_with = "status::readable")]
    pub status: StageStatus,
}
