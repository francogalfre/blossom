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
        .filter(|adapter| is_off_or_gone(adapters, &adapter.identifier))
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

fn is_off_or_gone(adapters: &[Adapter], adapter_identifier: &AdapterIdentifier) -> bool {
    matches!(
        status(adapters, adapter_identifier),
        None | Some(AdapterStatus::Off)
    )
}

fn status(adapters: &[Adapter], adapter_identifier: &AdapterIdentifier) -> Option<AdapterStatus> {
    adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
        .map(|adapter| adapter.status)
}
