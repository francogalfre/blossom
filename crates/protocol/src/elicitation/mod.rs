mod choice;
mod form;
mod mode;
mod primitive;
mod property;
mod result;
#[cfg(test)]
mod tests;

pub use choice::TitledChoice;
pub use form::ElicitationForm;
pub use mode::ElicitationMode;
pub use primitive::PropertyType;
pub use property::ChoiceProperty;
pub use result::ElicitationResult;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ElicitationRequest {
    #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
    pub session_identifier: Option<String>,
    pub message: String,
    pub mode: ElicitationMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_schema: Option<ElicitationForm>,
}
