use serde::{Deserialize, Serialize};

use super::adapter::CatalogAdapter;
use super::entry::CatalogEntry;
use super::revocation::Revocation;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogIndex {
    pub catalog_version: u32,
    pub sequence: u64,
    pub commit: String,
    pub plugins: Vec<CatalogEntry>,
    pub adapters: Vec<CatalogAdapter>,
    pub revoked: Vec<Revocation>,
}
