use super::SettingKey;
use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusedSetting {
    pub plugin: PluginIdentifier,
    pub key: SettingKey,
}
