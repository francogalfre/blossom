use blossom_application::plugin;

use super::description::PluginDescription;
use super::failure::PluginFailure;

#[derive(uniffi::Enum)]
pub enum PluginStatus {
    Loading,
    Loaded { description: PluginDescription },
    Failed { failure: PluginFailure },
}

impl From<plugin::PluginStatus> for PluginStatus {
    fn from(status: plugin::PluginStatus) -> Self {
        match status {
            plugin::PluginStatus::Loading => Self::Loading,
            plugin::PluginStatus::Loaded(description) => Self::Loaded {
                description: (*description).into(),
            },
            plugin::PluginStatus::Failed(failure) => Self::Failed {
                failure: failure.into(),
            },
        }
    }
}
