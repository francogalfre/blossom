use super::{FolderName, FolderRefusal};
use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusedFolder {
    pub plugin: PluginIdentifier,
    pub folder: FolderName,
    pub refusal: FolderRefusal,
}
