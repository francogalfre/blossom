use super::{PackageFailure, PackageIdentifier, PackageListing, PackageReport, Trial};
use crate::adapter::StopReason;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageState {
    pub listing: PackageListing,
    pub changed_hooks: Vec<PackageIdentifier>,
    pub failure: Option<PackageFailure>,
}

impl PackageState {
    pub fn record(&mut self, report: &PackageReport) {
        match report {
            PackageReport::Listed(listing) => self.listing = listing.clone(),
            PackageReport::Installed {
                outcome: Ok(listing),
                ..
            } => {
                self.listing = listing.clone();
                self.failure = None;
            }
            PackageReport::Installed {
                identifier,
                outcome: Err(detail),
            } => {
                self.failure = Some(PackageFailure::Refused {
                    identifier: identifier.clone(),
                    detail: detail.clone(),
                });
            }
            PackageReport::Restored { listing, .. } => self.listing = listing.clone(),
        }
    }

    pub fn presented(&mut self, identifier: &PackageIdentifier) -> Option<Trial> {
        let trial = self.end_trial(identifier)?;
        if trial.has_other_hooks && !self.changed_hooks.contains(identifier) {
            self.changed_hooks.push(identifier.clone());
        }
        Some(trial)
    }

    pub fn failed(&mut self, identifier: &PackageIdentifier, reason: StopReason) -> Option<Trial> {
        let trial = self.end_trial(identifier)?;
        self.failure = Some(PackageFailure::DidNotStart {
            identifier: identifier.clone(),
            version: trial.version,
            reason,
            previous: trial.previous,
        });
        Some(trial)
    }

    fn end_trial(&mut self, identifier: &PackageIdentifier) -> Option<Trial> {
        let position = self
            .listing
            .trials
            .iter()
            .position(|trial| &trial.identifier == identifier)?;
        Some(self.listing.trials.remove(position))
    }
}
