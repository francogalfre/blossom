use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::limits::MAXIMUM_KEPT_LENGTH;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KeptText {
    #[schemars(length(max = MAXIMUM_KEPT_LENGTH))]
    pub text: String,
}
