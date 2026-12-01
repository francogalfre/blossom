pub(super) mod refusal;
mod refused;

use blossom_application::plugin::{Access, Folder};
pub use refused::PluginRefusedFolder;

#[derive(uniffi::Record)]
pub struct PluginFolder {
    pub name: String,
    pub title: String,
    pub chosen: Option<String>,
}

impl PluginFolder {
    pub fn all(asked: &[Folder], access: &Access) -> Vec<Self> {
        asked
            .iter()
            .map(|folder| Self {
                name: folder.name.0.clone(),
                title: folder.title.clone(),
                chosen: access.folders.get(&folder.name).cloned(),
            })
            .collect()
    }
}
