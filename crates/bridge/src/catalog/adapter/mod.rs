mod failure;
mod installed;
mod offered;

#[cfg(test)]
mod tests;

use blossom_application::catalog::CatalogListing;
use blossom_application::state::NotchState;

pub use failure::AdapterFailure;
pub use installed::InstalledAdapter;
pub use offered::OfferedAdapter;

#[derive(uniffi::Record)]
pub struct AdapterCatalog {
    pub installed: Vec<InstalledAdapter>,
    pub available: Vec<OfferedAdapter>,
    pub installing: Option<String>,
    pub failure: Option<AdapterFailure>,
}

impl From<&NotchState> for AdapterCatalog {
    fn from(state: &NotchState) -> Self {
        let listed = match &state.catalog.listing {
            CatalogListing::Listed(catalog) => Some(catalog),
            CatalogListing::Closed | CatalogListing::Reading => None,
        };
        let packages = &state.packages.listing.packages;
        Self {
            installed: packages
                .iter()
                .map(|package| InstalledAdapter::of(package, state))
                .collect(),
            available: listed
                .map(|catalog| {
                    catalog
                        .adapters
                        .iter()
                        .filter(|adapter| {
                            !packages
                                .iter()
                                .any(|package| package.identifier == adapter.identifier)
                        })
                        .map(|adapter| OfferedAdapter::of(adapter, &catalog.commit, state))
                        .collect()
                })
                .unwrap_or_default(),
            installing: state
                .catalog
                .installing
                .as_ref()
                .map(|identifier| identifier.0.clone()),
            failure: state
                .packages
                .failure
                .as_ref()
                .map(|failure| AdapterFailure::of(failure, state)),
        }
    }
}
