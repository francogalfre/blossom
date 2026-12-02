use blossom_application::plugin;

use super::timer::PluginTimer;

#[derive(uniffi::Record)]
pub struct PluginIndicator {
    pub label: String,
    pub value: String,
    #[uniffi(default = None)]
    pub timer: Option<PluginTimer>,
}

impl PluginIndicator {
    pub(super) fn of(indicator: plugin::Indicator, timer: Option<plugin::Timer>) -> Self {
        Self {
            label: indicator.label,
            value: indicator.value,
            timer: timer.map(PluginTimer::from),
        }
    }
}
