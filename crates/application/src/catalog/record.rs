use super::Revocation;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogRecord {
    pub sequence: u64,
    pub revoked: Vec<Revocation>,
}
