use blossom_application::catalog::CatalogListing;
use blossom_application::package::{PackageOrigin, ResolvedPackage};
use blossom_application::state::NotchState;

use super::OfferedAdapter;

#[derive(uniffi::Record)]
pub struct InstalledAdapter {
    pub identifier: String,
    pub display_name: String,
    pub tool: String,
    pub version: String,
    pub is_included: bool,
    pub update: Option<OfferedAdapter>,
    pub update_changes_hooks: bool,
    pub trying: Option<String>,
    pub has_changed_hooks: bool,
    pub withdrawn: Option<String>,
}

impl InstalledAdapter {
    pub(super) fn of(package: &ResolvedPackage, state: &NotchState) -> Self {
        let newer = match &state.catalog.listing {
            CatalogListing::Listed(catalog) => catalog
                .adapters
                .iter()
                .find(|adapter| {
                    adapter.identifier == package.identifier && adapter.version > package.version
                })
                .map(|adapter| (adapter, &catalog.commit)),
            CatalogListing::Closed | CatalogListing::Reading => None,
        };
        Self {
            identifier: package.identifier.0.clone(),
            display_name: package.display_name.clone(),
            tool: package.tool.display_name.clone(),
            version: package.version.to_string(),
            is_included: package.origin == PackageOrigin::Included,
            update_changes_hooks: newer
                .is_some_and(|(adapter, _)| adapter.has_other_hooks_than(package)),
            update: newer.map(|(adapter, commit)| OfferedAdapter::of(adapter, commit, state)),
            trying: state
                .packages
                .listing
                .trial(&package.identifier)
                .map(|trial| trial.version.to_string()),
            has_changed_hooks: state.packages.changed_hooks.contains(&package.identifier),
            withdrawn: state
                .plugins
                .revoked
                .iter()
                .find(|revocation| revocation.digest == package.digest)
                .map(|revocation| revocation.reason.clone()),
        }
    }
}
