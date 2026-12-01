use blossom_domain::agent::AgentIdentifier;

use super::{Adapter, AdapterIdentifier, AdapterStatus, StopReason};
use crate::configuration::{AdapterCommand, ConfiguredAdapter};
use crate::state::NotchState;

pub(crate) fn connect(
    state: &mut NotchState,
    adapter_identifier: &AdapterIdentifier,
    display_name: String,
    agent_identifiers: Vec<AgentIdentifier>,
) {
    if let Some(adapter) = with_a_process(state, adapter_identifier) {
        adapter.status = AdapterStatus::Running;
        adapter.display_name = Some(display_name);
        adapter.agent_identifiers = agent_identifiers;
    }
}

pub(crate) fn stop(
    state: &mut NotchState,
    adapter_identifier: &AdapterIdentifier,
    reason: StopReason,
) {
    if let Some(adapter) = with_a_process(state, adapter_identifier) {
        adapter.status = AdapterStatus::Stopped(reason);
        forget_sessions(state, adapter_identifier);
    }
}

pub(crate) fn switch(state: &mut NotchState, adapter_identifier: &AdapterIdentifier, is_on: bool) {
    let Some(adapter) = find(state, adapter_identifier) else {
        return;
    };
    match (is_on, adapter.status) {
        (true, AdapterStatus::Off) => adapter.status = AdapterStatus::Starting,
        (true, _) | (false, AdapterStatus::Off) => {}
        (false, _) => {
            adapter.status = AdapterStatus::Off;
            forget_sessions(state, adapter_identifier);
        }
    }
}

pub(crate) fn restart(state: &mut NotchState, adapter_identifier: &AdapterIdentifier) {
    if let Some(adapter) = find(state, adapter_identifier)
        && matches!(adapter.status, AdapterStatus::Stopped(_))
    {
        adapter.status = AdapterStatus::Starting;
    }
}

pub(crate) fn add(state: &mut NotchState, command_line: &str) {
    let Some(command) = AdapterCommand::parse(command_line) else {
        return;
    };
    let is_configured = state
        .adapters
        .iter()
        .any(|adapter| adapter.command == command);
    if !is_configured {
        state.minted_adapter_count += 1;
        state.adapters.push(Adapter::new(
            state.minted_adapter_count,
            ConfiguredAdapter {
                command,
                is_enabled: true,
            },
        ));
    }
}

pub(crate) fn remove(state: &mut NotchState, adapter_identifier: &AdapterIdentifier) {
    forget_sessions(state, adapter_identifier);
    let Some(position) = state
        .adapters
        .iter()
        .position(|adapter| &adapter.identifier == adapter_identifier)
    else {
        return;
    };
    let removed = state.adapters.remove(position);
    state
        .agents
        .retain(|agent| !removed.agent_identifiers.contains(&agent.identifier));
}

fn find<'state>(
    state: &'state mut NotchState,
    adapter_identifier: &AdapterIdentifier,
) -> Option<&'state mut Adapter> {
    state
        .adapters
        .iter_mut()
        .find(|adapter| &adapter.identifier == adapter_identifier)
}

fn with_a_process<'state>(
    state: &'state mut NotchState,
    adapter_identifier: &AdapterIdentifier,
) -> Option<&'state mut Adapter> {
    find(state, adapter_identifier).filter(|adapter| adapter.status.has_process())
}

fn forget_sessions(state: &mut NotchState, adapter_identifier: &AdapterIdentifier) {
    let Some(adapter) = state
        .adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
    else {
        return;
    };
    let agent_identifiers = &adapter.agent_identifiers;
    state
        .sessions
        .retain(|session| !agent_identifiers.contains(&session.agent_identifier));
    let sessions = &state.sessions;
    state.requests.retain(|request| {
        sessions
            .iter()
            .any(|session| session.identifier == request.session_identifier)
    });
}
