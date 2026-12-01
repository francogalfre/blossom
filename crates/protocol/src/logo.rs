use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Logo {
    Catalog(#[schemars(regex(pattern = "^[a-z0-9]{1,32}$"))] String),
    Path(#[schemars(length(max = 8192))] String),
}

pub(crate) fn readable<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<Option<Logo>, Source::Error> {
    let logo = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(logo).ok())
}
