use blossom_application::plugin;

#[derive(uniffi::Record)]
pub struct PluginIndicator {
    pub label: String,
    pub value: String,
}

impl From<plugin::Indicator> for PluginIndicator {
    fn from(indicator: plugin::Indicator) -> Self {
        Self {
            label: indicator.label,
            value: indicator.value,
        }
    }
}
