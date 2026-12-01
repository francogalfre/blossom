use blossom_domain::logo::Logo;

use crate::plugin::{Access, Contributions, FolderName, PluginIdentifier, SettingKey};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub identifier: PluginIdentifier,
    pub version: String,
    pub display_name: String,
    pub description: String,
    pub logo: Option<Logo>,
    pub size: u64,
    pub digest: String,
    pub asks: Access,
    pub folders: Vec<FolderName>,
    pub settings: Vec<SettingKey>,
    pub hidden: Vec<String>,
    pub contributions: Contributions,
    pub has_passed: bool,
}
