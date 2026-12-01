use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::ChoiceProperty;
use super::property::readable;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ElicitationForm {
    #[serde(deserialize_with = "readable")]
    pub properties: BTreeMap<String, Option<ChoiceProperty>>,
}
