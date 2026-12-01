use super::{Adapter, AdapterIdentifier};
use crate::configuration::AdapterCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    Start {
        adapter_identifier: AdapterIdentifier,
        command: AdapterCommand,
    },
    Stop(AdapterIdentifier),
}

pub fn launches(previous: &[Adapter], adapters: &[Adapter]) -> Vec<Launch> {
    let stops = previous
        .iter()
        .filter(|adapter| adapter.status.has_process())
        .filter(|adapter| !has_a_process(adapters, &adapter.identifier))
        .map(|adapter| Launch::Stop(adapter.identifier.clone()));
    let starts = adapters
        .iter()
        .filter(|adapter| adapter.status.has_process())
        .filter(|adapter| !has_a_process(previous, &adapter.identifier))
        .map(|adapter| Launch::Start {
            adapter_identifier: adapter.identifier.clone(),
            command: adapter.command.clone(),
        });
    stops.chain(starts).collect()
}

fn has_a_process(adapters: &[Adapter], adapter_identifier: &AdapterIdentifier) -> bool {
    adapters
        .iter()
        .any(|adapter| &adapter.identifier == adapter_identifier && adapter.status.has_process())
}
