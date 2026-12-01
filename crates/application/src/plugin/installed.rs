use super::{PluginIdentifier, PluginStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPlugin {
    pub identifier: PluginIdentifier,
    pub status: PluginStatus,
}
