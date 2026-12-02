use super::{PackageOrigin, ResolvedPackage};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageTrust {
    pub installed: Vec<String>,
    pub revoked: Vec<String>,
}

impl PackageTrust {
    pub fn chosen(&self, candidates: Vec<ResolvedPackage>) -> Option<ResolvedPackage> {
        candidates
            .into_iter()
            .filter(|package| {
                package.origin == PackageOrigin::Included
                    || self.installed.contains(&package.digest)
            })
            .max_by(|one, other| {
                one.version
                    .cmp(&other.version)
                    .then_with(|| is_included(one).cmp(&is_included(other)))
            })
    }

    pub fn is_revoked(&self, package: &ResolvedPackage) -> bool {
        self.revoked.contains(&package.digest)
    }
}

fn is_included(package: &ResolvedPackage) -> bool {
    package.origin == PackageOrigin::Included
}
