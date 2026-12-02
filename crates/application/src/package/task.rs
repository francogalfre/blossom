use std::sync::Arc;

use super::{PackageFile, PackageIdentifier};
use crate::adapter::AdapterIdentifier;
use crate::catalog::{CatalogAdapter, CatalogReport};
use crate::configuration::AdapterSource;
use crate::event::Event;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageTask {
    Install {
        adapter: Box<CatalogAdapter>,
        files: Arc<[PackageFile]>,
    },
    Keep(PackageIdentifier),
    Restore {
        identifier: PackageIdentifier,
        revoked: Vec<String>,
    },
}

pub fn package_tasks(
    previous_state: &NotchState,
    event: &Event,
    current_state: &NotchState,
) -> Vec<PackageTask> {
    let ended = |adapter_identifier: &AdapterIdentifier| {
        package_of(previous_state, adapter_identifier).filter(|identifier| {
            previous_state.packages.listing.trial(identifier).is_some()
                && current_state.packages.listing.trial(identifier).is_none()
        })
    };
    match event {
        Event::CatalogReported(CatalogReport::Fetched {
            adapter,
            outcome: Ok(files),
        }) if current_state.catalog.is_installing(adapter) => vec![PackageTask::Install {
            adapter: adapter.clone(),
            files: Arc::clone(files),
        }],
        Event::AdapterConnected {
            adapter_identifier, ..
        } => ended(adapter_identifier)
            .map(PackageTask::Keep)
            .into_iter()
            .collect(),
        Event::AdapterStopped {
            adapter_identifier, ..
        } => ended(adapter_identifier)
            .map(|identifier| PackageTask::Restore {
                identifier,
                revoked: current_state
                    .plugins
                    .revoked
                    .iter()
                    .map(|revocation| revocation.digest.clone())
                    .collect(),
            })
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn package_of(
    state: &NotchState,
    adapter_identifier: &AdapterIdentifier,
) -> Option<PackageIdentifier> {
    state
        .adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
        .and_then(|adapter| match &adapter.source {
            AdapterSource::Package { identifier, .. } => Some(identifier.clone()),
            AdapterSource::Command(_) => None,
        })
}
