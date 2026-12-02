use super::{
    Access, Contributions, Indicator, PluginFailure, PluginIdentifier, PluginStatus, Timer,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPlugin {
    pub identifier: PluginIdentifier,
    pub status: PluginStatus,
    pub indicator: Option<Indicator>,
    pub timer: Option<Timer>,
    pub is_indicator_fresh: bool,
    pub unavailability: Option<PluginFailure>,
    pub generation: u64,
    pub waking: Option<u64>,
    pub wakes: Vec<u64>,
    pub alerts: Vec<u64>,
}

impl InstalledPlugin {
    pub fn new(identifier: PluginIdentifier, status: PluginStatus) -> Self {
        Self {
            identifier,
            status,
            indicator: None,
            timer: None,
            is_indicator_fresh: false,
            unavailability: None,
            generation: 0,
            waking: None,
            wakes: Vec::new(),
            alerts: Vec::new(),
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
