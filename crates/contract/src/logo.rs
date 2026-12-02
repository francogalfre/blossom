use blossom_protocol::logo::Logo;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

pub(crate) fn readable<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<Option<Logo>, Source::Error> {
    let logo = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(logo).ok())
}
