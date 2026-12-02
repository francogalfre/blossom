use super::changes::forget_sessions;
use super::{Adapter, AdapterIdentifier, AdapterStatus, StopReason};
use crate::configuration::{AdapterSource, ConfiguredAdapter};
use crate::package::{PackageIdentifier, package_of};
use crate::state::NotchState;

pub(crate) fn rerun(state: &mut NotchState, identifier: &PackageIdentifier) {
    let running: Vec<AdapterIdentifier> = state
        .adapters
        .iter()
        .filter(|adapter| package_of(state, &adapter.identifier).as_ref() == Some(identifier))
        .filter(|adapter| adapter.status != AdapterStatus::Off)
        .map(|adapter| adapter.identifier.clone())
        .collect();
    for adapter_identifier in running {
        forget_sessions(state, &adapter_identifier);
        if let Some(adapter) = state
            .adapters
            .iter_mut()
            .find(|adapter| adapter.identifier == adapter_identifier)
        {
            adapter.generation += 1;
            adapter.status = AdapterStatus::Starting;
        }
    }
}

pub(crate) fn add(state: &mut NotchState, identifier: &PackageIdentifier) {
    let is_configured = state
        .adapters
        .iter()
        .any(|adapter| package_of(state, &adapter.identifier).as_ref() == Some(identifier));
    if !is_configured {
        state.minted_adapter_count += 1;
        state.adapters.push(Adapter::new(
            state.minted_adapter_count,
            ConfiguredAdapter {
                source: AdapterSource::Package {
                    identifier: identifier.clone(),
                    arguments: Vec::new(),
                },
                is_enabled: true,
                acting_agents: Vec::new(),
            },
        ));
    }
}

pub(crate) fn withdraw_the_revoked(state: &mut NotchState) {
    let revoked: Vec<AdapterIdentifier> = state
        .adapters
        .iter()
        .filter(|adapter| adapter.status.has_process())
        .filter(|adapter| {
            package_of(state, &adapter.identifier)
                .and_then(|identifier| state.packages.package(&identifier))
                .is_some_and(|package| state.plugins.is_revoked(&package.digest))
        })
        .map(|adapter| adapter.identifier.clone())
        .collect();
    for adapter_identifier in revoked {
        if let Some(adapter) = state
            .adapters
            .iter_mut()
            .find(|adapter| adapter.identifier == adapter_identifier)
        {
            adapter.status = AdapterStatus::Stopped(StopReason::Revoked);
        }
    }
}
