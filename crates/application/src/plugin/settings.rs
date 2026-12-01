use std::collections::BTreeMap;

use super::{Access, SettingKey};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginSettings {
    pub is_enabled: bool,
    pub granted: Access,
    pub values: BTreeMap<SettingKey, String>,
}
