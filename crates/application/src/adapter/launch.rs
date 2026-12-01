use super::{Adapter, AdapterIdentifier, AdapterStatus};
use crate::configuration::AdapterCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    Start {
        adapter_identifier: AdapterIdentifier,
        command: AdapterCommand,
    },
    End(AdapterIdentifier),
}

pub fn launches(previous: &[Adapter], adapters: &[Adapter]) -> Vec<Launch> {
    let ends = previous
        .iter()
        .filter(|adapter| adapter.status.has_process())
        .filter(|adapter| must_end(adapters, &adapter.identifier))
        .map(|adapter| Launch::End(adapter.identifier.clone()));
    let starts = adapters
        .iter()
        .filter(|adapter| adapter.status.has_process())
        .filter(|adapter| !has_a_process(previous, &adapter.identifier))
        .map(|adapter| Launch::Start {
            adapter_identifier: adapter.identifier.clone(),
            command: adapter.command.clone(),
        });
    ends.chain(starts).collect()
}

pub fn has_a_process(adapters: &[Adapter], adapter_identifier: &AdapterIdentifier) -> bool {
    status(adapters, adapter_identifier).is_some_and(AdapterStatus::has_process)
}

fn must_end(adapters: &[Adapter], adapter_identifier: &AdapterIdentifier) -> bool {
    match status(adapters, adapter_identifier) {
        None | Some(AdapterStatus::Off) => true,
        Some(AdapterStatus::Stopped(reason)) => reason.leaves_a_process(),
        Some(AdapterStatus::Starting | AdapterStatus::Running) => false,
    }
}

fn status(adapters: &[Adapter], adapter_identifier: &AdapterIdentifier) -> Option<AdapterStatus> {
    adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
        .map(|adapter| adapter.status)
}
