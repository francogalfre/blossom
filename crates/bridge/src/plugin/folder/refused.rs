use blossom_application::plugin::RefusedFolder;

use super::refusal::PluginFolderRefusal;

#[derive(uniffi::Record)]
pub struct PluginRefusedFolder {
    pub plugin_identifier: String,
    pub folder: String,
    pub refusal: PluginFolderRefusal,
}

impl From<RefusedFolder> for PluginRefusedFolder {
    fn from(refused: RefusedFolder) -> Self {
        Self {
            plugin_identifier: refused.plugin.0,
            folder: refused.folder.0,
            refusal: refused.refusal.into(),
        }
    }
}
