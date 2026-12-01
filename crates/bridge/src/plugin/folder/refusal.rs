use blossom_application::plugin::FolderRefusal;

#[derive(uniffi::Enum)]
pub enum PluginFolderRefusal {
    WholeHome,
    OutsideHome,
    NotAFolder,
}

impl From<FolderRefusal> for PluginFolderRefusal {
    fn from(refusal: FolderRefusal) -> Self {
        match refusal {
            FolderRefusal::WholeHome => Self::WholeHome,
            FolderRefusal::OutsideHome => Self::OutsideHome,
            FolderRefusal::NotAFolder => Self::NotAFolder,
        }
    }
}
