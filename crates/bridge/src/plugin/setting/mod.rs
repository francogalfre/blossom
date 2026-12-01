mod refused;

use std::collections::BTreeMap;

use blossom_application::plugin::{Setting, SettingKey};
pub use refused::PluginRefusedSetting;

#[derive(uniffi::Record)]
pub struct PluginSetting {
    pub key: String,
    pub title: String,
    pub help: Option<String>,
    pub default_value: String,
    pub value: Option<String>,
}

impl PluginSetting {
    pub fn all(declared: &[Setting], chosen: &BTreeMap<SettingKey, String>) -> Vec<Self> {
        declared
            .iter()
            .map(|setting| Self {
                key: setting.key.0.clone(),
                title: setting.title.clone(),
                help: setting.help.clone(),
                default_value: setting.default.clone(),
                value: chosen.get(&setting.key).cloned(),
            })
            .collect()
    }
}
