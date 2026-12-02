use super::{PackageIdentifier, PackageListing};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageReport {
    Listed(PackageListing),
    Installed {
        identifier: PackageIdentifier,
        outcome: Result<PackageListing, String>,
    },
    Restored {
        identifier: PackageIdentifier,
        listing: PackageListing,
    },
}
