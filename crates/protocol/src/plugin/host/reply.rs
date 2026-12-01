use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Refusal;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HostReply<Answer> {
    Answered(Answer),
    Refused(Refusal),
}
