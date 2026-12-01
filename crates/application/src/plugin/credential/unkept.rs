use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnkeptCredential {
    pub plugin: PluginIdentifier,
    pub host: String,
}
