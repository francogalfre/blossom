#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginRecord {
    pub alarm: Option<u64>,
    pub kept: String,
}

impl PluginRecord {
    pub fn is_empty(&self) -> bool {
        self.alarm.is_none() && self.kept.is_empty()
    }
}
