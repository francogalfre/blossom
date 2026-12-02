use super::{
    CatalogAdapter, CatalogEntry, CatalogFailure, CatalogIntent, CatalogListing, CatalogReport,
};
use crate::package::{PackageIdentifier, PackageState};
use crate::plugin::{PluginIdentifier, PluginRegistry};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogState {
    pub sequence: u64,
    pub digest: String,
    pub listing: CatalogListing,
    pub adding: Option<PluginIdentifier>,
    pub installing: Option<PackageIdentifier>,
    pub failure: Option<CatalogFailure>,
}

impl CatalogState {
    pub fn entry(&self, identifier: &PluginIdentifier) -> Option<&CatalogEntry> {
        match &self.listing {
            CatalogListing::Listed(catalog) => catalog
                .entries
                .iter()
                .find(|entry| &entry.identifier == identifier),
            CatalogListing::Closed | CatalogListing::Reading => None,
        }
    }

    pub fn adapter(&self, identifier: &PackageIdentifier) -> Option<&CatalogAdapter> {
        match &self.listing {
            CatalogListing::Listed(catalog) => catalog
                .adapters
                .iter()
                .find(|adapter| &adapter.identifier == identifier),
            CatalogListing::Closed | CatalogListing::Reading => None,
        }
    }

    pub fn can_install(
        &self,
        adapter: &CatalogAdapter,
        plugins: &PluginRegistry,
        packages: &PackageState,
    ) -> bool {
        let is_newer = packages
            .listing
            .package(&adapter.identifier)
            .is_none_or(|installed| installed.version < adapter.version);
        is_newer
            && !plugins.is_revoked(&adapter.digest)
            && packages.listing.trial(&adapter.identifier).is_none()
    }

    pub fn manage(
        &mut self,
        intent: &CatalogIntent,
        plugins: &mut PluginRegistry,
        packages: &mut PackageState,
    ) {
        let is_busy = self.adding.is_some() || self.installing.is_some();
        match intent {
            CatalogIntent::Browse => {
                if self.listing != CatalogListing::Reading && !is_busy {
                    self.listing = CatalogListing::Reading;
                    self.failure = None;
                }
            }
            CatalogIntent::Add(identifier) => {
                let can_be_added = self
                    .entry(identifier)
                    .is_some_and(|entry| !plugins.is_revoked(&entry.digest));
                if !is_busy && can_be_added {
                    self.adding = Some(identifier.clone());
                    self.failure = None;
                    plugins.rejection = None;
                }
            }
            CatalogIntent::Install(identifier) => {
                let can_be_installed = self
                    .adapter(identifier)
                    .is_some_and(|adapter| self.can_install(adapter, plugins, packages));
                if !is_busy && can_be_installed {
                    self.installing = Some(identifier.clone());
                    self.failure = None;
                    packages.failure = None;
                }
            }
        }
    }

    pub fn record(&mut self, report: &CatalogReport, plugins: &mut PluginRegistry) {
        match report {
            CatalogReport::Read(outcome) if self.listing == CatalogListing::Reading => {
                match outcome {
                    Ok(catalog) if catalog.sequence < self.sequence => {
                        self.listing = CatalogListing::Closed;
                        self.failure = Some(CatalogFailure::Older {
                            accepted: self.sequence,
                            served: catalog.sequence,
                        });
                    }
                    Ok(catalog)
                        if catalog.sequence == self.sequence
                            && !self.digest.is_empty()
                            && catalog.digest != self.digest =>
                    {
                        self.listing = CatalogListing::Closed;
                        self.failure = Some(CatalogFailure::Rewritten(catalog.sequence));
                    }
                    Ok(catalog) => {
                        self.sequence = catalog.sequence;
                        self.digest = catalog.digest.clone();
                        plugins.revoke(&catalog.revoked);
                        self.listing = CatalogListing::Listed(catalog.clone());
                    }
                    Err(failure) => {
                        self.listing = CatalogListing::Closed;
                        self.failure = Some(failure.clone());
                    }
                }
            }
            CatalogReport::Downloaded {
                entry,
                outcome: Err(failure),
            } if self.adding.as_ref() == Some(&entry.identifier) => {
                self.adding = None;
                self.failure = Some(failure.clone());
            }
            CatalogReport::Fetched {
                adapter,
                outcome: Err(failure),
            } if self.installing.as_ref() == Some(&adapter.identifier) => {
                self.installing = None;
                self.failure = Some(failure.clone());
            }
            CatalogReport::Read(_)
            | CatalogReport::Downloaded { .. }
            | CatalogReport::Fetched { .. } => {}
        }
    }

    pub fn is_installing(&self, adapter: &CatalogAdapter) -> bool {
        self.installing.as_ref() == Some(&adapter.identifier)
            && self.adapter(&adapter.identifier) == Some(adapter)
    }

    pub fn is_awaiting(&self, entry: &CatalogEntry) -> bool {
        self.adding.as_ref() == Some(&entry.identifier)
            && self.entry(&entry.identifier) == Some(entry)
    }
}
