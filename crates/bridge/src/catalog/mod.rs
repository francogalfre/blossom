mod adapter;
mod entry;
mod failure;
mod intent;
mod standing;
mod status;

#[cfg(test)]
mod tests;

use blossom_application::catalog::CatalogListing;
use blossom_application::state::NotchState;

pub use adapter::AdapterCatalog;
use entry::CatalogPlugin;
use failure::CatalogFailure;
pub use intent::CatalogIntent;
use status::CatalogStatus;

#[derive(uniffi::Record)]
pub struct PluginCatalog {
    pub status: CatalogStatus,
    pub entries: Vec<CatalogPlugin>,
    pub failure: Option<CatalogFailure>,
    pub adding: Option<String>,
}

impl From<&NotchState> for PluginCatalog {
    fn from(state: &NotchState) -> Self {
        let catalog = &state.catalog;
        let (status, entries) = match &catalog.listing {
            CatalogListing::Closed => (CatalogStatus::Closed, Vec::new()),
            CatalogListing::Reading => (CatalogStatus::Reading, Vec::new()),
            CatalogListing::Listed(listed) => (
                CatalogStatus::Listed,
                listed
                    .entries
                    .iter()
                    .map(|entry| CatalogPlugin::of(entry, &listed.commit, &state.plugins))
                    .collect(),
            ),
        };
        Self {
            status,
            entries,
            failure: catalog.failure.clone().map(CatalogFailure::from),
            adding: catalog
                .adding
                .as_ref()
                .map(|identifier| identifier.0.clone()),
        }
    }
}
