use super::{PluginDescription, PluginFailure, PluginIdentifier, Rejection};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginReport {
    Found(Vec<PluginIdentifier>),
    Described {
        identifier: PluginIdentifier,
        outcome: Result<PluginDescription, PluginFailure>,
    },
    Installed {
        identifier: PluginIdentifier,
        description: PluginDescription,
    },
    Rejected(Rejection),
}
