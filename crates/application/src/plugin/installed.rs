use super::{Access, Contributions, Indicator, PluginFailure, PluginIdentifier, PluginStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPlugin {
    pub identifier: PluginIdentifier,
    pub status: PluginStatus,
    pub indicator: Option<Indicator>,
    pub is_indicator_fresh: bool,
    pub unavailability: Option<PluginFailure>,
    pub generation: u64,
}

impl InstalledPlugin {
    pub fn new(identifier: PluginIdentifier, status: PluginStatus) -> Self {
        Self {
            identifier,
            status,
            indicator: None,
            is_indicator_fresh: false,
            unavailability: None,
            generation: 0,
        }
    }

    pub fn contributions(&self) -> Option<&Contributions> {
        match &self.status {
            PluginStatus::Loaded(description) => Some(&description.contributions),
            PluginStatus::Loading | PluginStatus::Failed(_) => None,
        }
    }

    pub fn asks(&self) -> Option<&Access> {
        match &self.status {
            PluginStatus::Loaded(description) => Some(&description.asks),
            PluginStatus::Loading | PluginStatus::Failed(_) => None,
        }
    }
}
