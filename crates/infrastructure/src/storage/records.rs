use std::collections::BTreeMap;

use blossom_application::plugin::{PluginIdentifier, PluginRecord};
use blossom_protocol::plugin::MAXIMUM_KEPT_LENGTH;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Serialize, Deserialize)]
pub(super) struct RecordDocument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alarm: Option<u64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    kept: String,
}

pub(super) fn records(document: Map<String, Value>) -> BTreeMap<PluginIdentifier, PluginRecord> {
    document
        .into_iter()
        .filter_map(|(identifier, record)| {
            let record: RecordDocument = serde_json::from_value(record).ok()?;
            let record = PluginRecord {
                alarm: record.alarm,
                kept: record.kept,
            };
            let is_kept = !record.is_empty() && record.kept.len() <= MAXIMUM_KEPT_LENGTH;
            is_kept.then_some((PluginIdentifier(identifier), record))
        })
        .collect()
}

pub(super) fn document(
    records: &BTreeMap<PluginIdentifier, PluginRecord>,
) -> BTreeMap<&str, RecordDocument> {
    records
        .iter()
        .map(|(identifier, record)| {
            (
                identifier.0.as_str(),
                RecordDocument {
                    alarm: record.alarm,
                    kept: record.kept.clone(),
                },
            )
        })
        .collect()
}
