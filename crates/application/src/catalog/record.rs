use super::Revocation;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogRecord {
    pub sequence: u64,
    pub digest: String,
    pub revoked: Vec<Revocation>,
    pub installed: Vec<String>,
}
