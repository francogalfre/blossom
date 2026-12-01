use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revocation {
    pub digest: String,
    pub identifier: PluginIdentifier,
    pub version: String,
    pub reason: String,
}
