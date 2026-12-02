use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Answer {
    pub(crate) deployments: Vec<Listed>,
}

#[derive(Deserialize)]
pub(crate) struct Listed {
    pub(crate) name: String,
    #[serde(rename = "projectId")]
    pub(crate) project_identifier: Option<String>,
    #[serde(rename = "readyState")]
    pub(crate) ready_state: String,
    pub(crate) created: Option<u64>,
    pub(crate) target: Option<String>,
    pub(crate) meta: Option<BTreeMap<String, String>>,
    #[serde(rename = "inspectorUrl")]
    pub(crate) inspector: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Refused {
    pub(crate) error: Reason,
}

#[derive(Deserialize)]
pub(crate) struct Reason {
    #[serde(rename = "missingToken", default)]
    pub(crate) is_missing_token: bool,
}
