use crate::package::{PackageIdentifier, PackageTrust, ResolvedPackage};

pub trait AdapterPackages: Send + Sync {
    fn candidates(&self, identifier: &PackageIdentifier) -> Vec<ResolvedPackage>;

    fn resolve(
        &self,
        identifier: &PackageIdentifier,
        trust: &PackageTrust,
    ) -> Option<ResolvedPackage> {
        trust.chosen(self.candidates(identifier))
    }
}
