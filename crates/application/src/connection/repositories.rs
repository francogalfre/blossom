#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RepositoryListing {
    #[default]
    Closed,
    Reading,
    Listed(Vec<String>),
    Failed(RepositoriesFault),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepositoriesFault {
    SignedOut,
    Failed,
}
