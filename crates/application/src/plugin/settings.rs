use std::collections::{BTreeMap, BTreeSet};

use super::{Access, SettingKey};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginSettings {
    pub is_enabled: bool,
    pub granted: Access,
    pub values: BTreeMap<SettingKey, String>,
    pub credentials: BTreeSet<String>,
    pub is_alerting: bool,
}

impl PluginSettings {
    pub fn of_a_removed_plugin(&self) -> Self {
        Self {
            values: self.values.clone(),
            ..Self::default()
        }
    }
}
