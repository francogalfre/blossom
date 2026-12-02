use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AgentCapabilities {
    #[serde(default)]
    pub start: bool,
    #[serde(default)]
    pub prompt: bool,
    #[serde(default)]
    pub cancel: bool,
}

impl AgentCapabilities {
    pub fn is_none(&self) -> bool {
        !self.start && !self.prompt && !self.cancel
    }
}

pub(crate) fn readable<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<AgentCapabilities, Source::Error> {
    let capabilities = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(capabilities).unwrap_or_default())
}
