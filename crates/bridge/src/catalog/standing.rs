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
        more_tokens: Vec<String>,
        more_sends_with_token: Vec<String>,
        asks_more_alerts: bool,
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
                asks_more_alerts,
            } => Self::Replaces {
                more_network: asks_more.hosts.into_iter().collect(),
                more_sends: asks_more.sends.into_iter().collect(),
                more_files: asks_more.paths.into_iter().collect(),
                more_folders: more_folders.into_iter().map(|folder| folder.0).collect(),
                more_tokens: asks_more.credentials.into_keys().collect(),
                more_sends_with_token: asks_more.sends_with_credential.into_iter().collect(),
                asks_more_alerts,
            },
        }
    }
}
