use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LimitsSource {
    Files,
    Command,
}

pub(crate) fn readable<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<Option<LimitsSource>, Source::Error> {
    let source = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(source).ok())
}
