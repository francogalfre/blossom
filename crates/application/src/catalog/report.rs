use std::sync::Arc;

use super::{Catalog, CatalogAdapter, CatalogEntry, CatalogFailure};
use crate::package::PackageFile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogReport {
    Read(Result<Catalog, CatalogFailure>),
    Downloaded {
        entry: Box<CatalogEntry>,
        outcome: Result<Arc<[u8]>, CatalogFailure>,
    },
    Fetched {
        adapter: Box<CatalogAdapter>,
        outcome: Result<Arc<[PackageFile]>, CatalogFailure>,
    },
}
