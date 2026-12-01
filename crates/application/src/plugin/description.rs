use blossom_domain::logo::Logo;

use super::{Access, Contributions, Folder, FolderName};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDescription {
    pub display_name: String,
    pub logo: Option<Logo>,
    pub contributions: Contributions,
    pub asks: Access,
    pub folders: Vec<Folder>,
}

impl PluginDescription {
    pub fn asks_for_folder(&self, name: &FolderName) -> bool {
        self.folders.iter().any(|folder| &folder.name == name)
    }

    pub fn allows(&self, granted: &Access) -> Access {
        Access {
            hosts: self
                .asks
                .hosts
                .intersection(&granted.hosts)
                .cloned()
                .collect(),
            paths: self
                .asks
                .paths
                .intersection(&granted.paths)
                .cloned()
                .collect(),
            folders: granted
                .folders
                .iter()
                .filter(|(name, _)| self.asks_for_folder(name))
                .map(|(name, path)| (name.clone(), path.clone()))
                .collect(),
        }
    }
}
