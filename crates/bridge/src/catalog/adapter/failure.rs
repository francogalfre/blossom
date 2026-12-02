use blossom_application::package::{PackageFailure, PackageIdentifier};
use blossom_application::state::NotchState;

use crate::adapter::StopReason;

#[derive(uniffi::Enum)]
pub enum AdapterFailure {
    Refused {
        display_name: String,
        detail: String,
    },
    DidNotStart {
        display_name: String,
        version: String,
        reason: StopReason,
        previous: Option<String>,
    },
}

impl AdapterFailure {
    pub(super) fn of(failure: &PackageFailure, state: &NotchState) -> Self {
        match failure {
            PackageFailure::Refused { identifier, detail } => Self::Refused {
                display_name: name(identifier, state),
                detail: detail.clone(),
            },
            PackageFailure::DidNotStart {
                identifier,
                version,
                reason,
                previous,
            } => Self::DidNotStart {
                display_name: name(identifier, state),
                version: version.to_string(),
                reason: (*reason).into(),
                previous: previous.map(|previous| previous.to_string()),
            },
        }
    }
}

fn name(identifier: &PackageIdentifier, state: &NotchState) -> String {
    state
        .packages
        .listing
        .package(identifier)
        .map(|package| package.display_name.clone())
        .or_else(|| {
            state
                .catalog
                .adapter(identifier)
                .map(|adapter| adapter.display_name.clone())
        })
        .unwrap_or_else(|| identifier.0.clone())
}
