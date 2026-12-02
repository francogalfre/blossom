use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CatalogHook {
    pub target: PathBuf,
    pub digest: String,
}
