use std::path::PathBuf;

use super::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginIntent {
    Enable(PluginIdentifier),
    Disable(PluginIdentifier),
    Install(PathBuf),
    Remove(PluginIdentifier),
}
