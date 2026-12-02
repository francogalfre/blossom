use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::{PropertyType, TitledChoice};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChoiceProperty {
    #[serde(rename = "type")]
    pub property_type: PropertyType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "oneOf", default, skip_serializing_if = "Option::is_none")]
    pub titled: Option<Vec<TitledChoice>>,
    #[serde(rename = "enum", default, skip_serializing_if = "Option::is_none")]
    pub untitled: Option<Vec<String>>,
    #[serde(
        rename = "takesText",
        default,
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub takes_text: bool,
}

pub(super) fn readable<'wire, Source: Deserializer<'wire>>(
    deserializer: Source,
) -> Result<BTreeMap<String, Option<ChoiceProperty>>, Source::Error> {
    let properties = BTreeMap::<String, Value>::deserialize(deserializer)?;
    Ok(properties
        .into_iter()
        .map(|(name, property)| (name, serde_json::from_value(property).ok()))
        .collect())
}
