use super::{PackageIdentifier, ResolvedPackage, Trial};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageListing {
    pub packages: Vec<ResolvedPackage>,
    pub trials: Vec<Trial>,
}

impl PackageListing {
    pub fn trial(&self, identifier: &PackageIdentifier) -> Option<&Trial> {
        self.trials
            .iter()
            .find(|trial| &trial.identifier == identifier)
    }
}
