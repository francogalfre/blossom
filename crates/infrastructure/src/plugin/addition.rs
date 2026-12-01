use std::path::PathBuf;
use std::sync::Arc;

use blossom_application::catalog::CatalogEntry;

pub(super) enum Addition {
    File(PathBuf),
    Catalog {
        entry: Box<CatalogEntry>,
        module: Arc<[u8]>,
    },
}
