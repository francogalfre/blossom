use blossom_application::plugin;

#[derive(uniffi::Record)]
pub struct PluginMeter {
    pub label: String,
    pub value: Option<String>,
    pub fraction: Option<f64>,
}

impl From<plugin::Meter> for PluginMeter {
    fn from(meter: plugin::Meter) -> Self {
        Self {
            label: meter.label,
            value: meter.value,
            fraction: meter.progress.map(|progress| progress.fraction()),
        }
    }
}
