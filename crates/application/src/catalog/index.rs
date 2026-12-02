use super::{CatalogAdapter, CatalogEntry, Revocation};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    pub sequence: u64,
    pub digest: String,
    pub commit: String,
    pub entries: Vec<CatalogEntry>,
    pub adapters: Vec<CatalogAdapter>,
    pub revoked: Vec<Revocation>,
}
