use super::{PackageIdentifier, PackageVersion};
use crate::adapter::StopReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageFailure {
    Refused {
        identifier: PackageIdentifier,
        detail: String,
    },
    DidNotStart {
        identifier: PackageIdentifier,
        version: PackageVersion,
        reason: StopReason,
        previous: Option<PackageVersion>,
    },
}
