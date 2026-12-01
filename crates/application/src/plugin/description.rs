use blossom_domain::logo::Logo;

use std::collections::BTreeMap;

use super::{Access, Contributions, Folder, FolderName, Setting, SettingKey};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDescription {
    pub display_name: String,
    pub logo: Option<Logo>,
    pub digest: String,
    pub contributions: Contributions,
    pub asks: Access,
    pub folders: Vec<Folder>,
    pub settings: Vec<Setting>,
}

impl PluginDescription {
    pub fn asks_for_folder(&self, name: &FolderName) -> bool {
        self.folders.iter().any(|folder| &folder.name == name)
    }

    pub fn declares(&self, key: &SettingKey) -> bool {
        self.settings.iter().any(|setting| &setting.key == key)
    }

    pub fn values(&self, chosen: &BTreeMap<SettingKey, String>) -> BTreeMap<SettingKey, String> {
        self.settings
            .iter()
            .map(|setting| {
                let value = chosen.get(&setting.key).unwrap_or(&setting.default);
                (setting.key.clone(), value.clone())
            })
            .collect()
    }

    pub fn allows(&self, granted: &Access) -> Access {
        Access {
            sends: self
                .asks
                .sends
                .intersection(&granted.sends)
                .cloned()
                .collect(),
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
            settings: BTreeMap::new(),
        }
    }
}
