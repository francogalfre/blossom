use blossom_application::plugin::RefusedSetting;

#[derive(uniffi::Record)]
pub struct PluginRefusedSetting {
    pub plugin_identifier: String,
    pub key: String,
}

impl From<RefusedSetting> for PluginRefusedSetting {
    fn from(refused: RefusedSetting) -> Self {
        Self {
            plugin_identifier: refused.plugin.0,
            key: refused.key.0,
        }
    }
}
