use blossom_application::connection;

#[derive(uniffi::Enum)]
pub enum RepositoryListing {
    Closed,
    Reading,
    Listed { repositories: Vec<String> },
    Failed { fault: RepositoriesFault },
}

#[derive(uniffi::Enum)]
pub enum RepositoriesFault {
    SignedOut,
    Failed,
}

impl From<connection::RepositoryListing> for RepositoryListing {
    fn from(listing: connection::RepositoryListing) -> Self {
        match listing {
            connection::RepositoryListing::Closed => Self::Closed,
            connection::RepositoryListing::Reading => Self::Reading,
            connection::RepositoryListing::Listed(repositories) => Self::Listed { repositories },
            connection::RepositoryListing::Failed(fault) => Self::Failed {
                fault: match fault {
                    connection::RepositoriesFault::SignedOut => RepositoriesFault::SignedOut,
                    connection::RepositoriesFault::Failed => RepositoriesFault::Failed,
                },
            },
        }
    }
}
