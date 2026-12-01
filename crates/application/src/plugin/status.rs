use super::{PluginDescription, PluginFailure};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginStatus {
    Loading,
    Loaded(PluginDescription),
    Failed(PluginFailure),
}
