use blossom_application::catalog;

#[derive(uniffi::Enum)]
pub enum CatalogStanding {
    Available,
    Added,
    Replaces {
        more_network: Vec<String>,
        more_sends: Vec<String>,
        more_files: Vec<String>,
        more_folders: Vec<String>,
    },
}

impl From<catalog::Standing> for CatalogStanding {
    fn from(standing: catalog::Standing) -> Self {
        match standing {
            catalog::Standing::Available => Self::Available,
            catalog::Standing::Added => Self::Added,
            catalog::Standing::Replaces {
                asks_more,
                more_folders,
            } => Self::Replaces {
                more_network: asks_more.hosts.into_iter().collect(),
                more_sends: asks_more.sends.into_iter().collect(),
                more_files: asks_more.paths.into_iter().collect(),
                more_folders: more_folders.into_iter().map(|folder| folder.0).collect(),
            },
        }
    }
}
