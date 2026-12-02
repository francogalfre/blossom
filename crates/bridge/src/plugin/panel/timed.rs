use blossom_application::plugin;

use super::super::timer::PluginTimer;

#[derive(uniffi::Record)]
pub struct PluginTimedRow {
    pub title: String,
    pub subtitle: Option<String>,
    pub timer: PluginTimer,
}

impl From<plugin::TimedRow> for PluginTimedRow {
    fn from(row: plugin::TimedRow) -> Self {
        Self {
            title: row.title,
            subtitle: row.subtitle,
            timer: row.timer.into(),
        }
    }
}
