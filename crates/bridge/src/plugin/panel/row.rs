use blossom_application::plugin;

use crate::stage::StageStatus;

#[derive(uniffi::Record)]
pub struct PluginRow {
    pub title: String,
    pub subtitle: Option<String>,
    pub value: Option<String>,
    pub status: Option<StageStatus>,
}

impl From<plugin::Row> for PluginRow {
    fn from(row: plugin::Row) -> Self {
        Self {
            title: row.title,
            subtitle: row.subtitle,
            value: row.value,
            status: row.status.map(StageStatus::from),
        }
    }
}
