use std::sync::Arc;

use super::{Catalog, CatalogEntry, CatalogFailure};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogReport {
    Read(Result<Catalog, CatalogFailure>),
    Downloaded {
        entry: Box<CatalogEntry>,
        outcome: Result<Arc<[u8]>, CatalogFailure>,
    },
}
