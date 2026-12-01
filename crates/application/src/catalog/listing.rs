use super::Catalog;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CatalogListing {
    #[default]
    Closed,
    Reading,
    Listed(Catalog),
}
