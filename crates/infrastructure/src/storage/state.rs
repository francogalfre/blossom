use serde::Deserialize;

use super::catalog::CatalogDocument;

#[derive(Deserialize)]
pub(super) struct StateDocument {
    #[serde(default)]
    pub catalog: Option<CatalogDocument>,
}
