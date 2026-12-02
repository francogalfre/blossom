use crate::package::{PackageIdentifier, ResolvedPackage};

pub trait AdapterPackages: Send + Sync {
    fn resolve(&self, identifier: &PackageIdentifier) -> Option<ResolvedPackage>;
}
