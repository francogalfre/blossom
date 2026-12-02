use std::collections::HashSet;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use super::{Adapter, AdapterIdentifier, AdapterOrigin, AdapterStatus, StopReason};
use crate::configuration::{AdapterCommand, AdapterSource, ConfiguredAdapter};
use crate::connection::IncludedAdapter;
use crate::package::PackageIdentifier;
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

pub(crate) fn claim(
    state: &mut NotchState,
    adapter_identifier: &AdapterIdentifier,
    session_identifier: SessionIdentifier,
) {
    let is_claimable = state.session(&session_identifier).is_some()
        && with_a_process(state, adapter_identifier).is_some();
    if !is_claimable {
        return;
    }
    for adapter in &mut state.adapters {
        adapter
            .session_identifiers
            .retain(|claimed| claimed != &session_identifier);
    }
    if let Some(adapter) = find(state, adapter_identifier) {
        adapter.session_identifiers.push(session_identifier);
    }
}

pub(crate) fn forget_sessions_that_left(state: &mut NotchState) {
    let known_session_identifiers: HashSet<&SessionIdentifier> = state
        .sessions
        .iter()
        .chain(&state.dismissed_sessions)
        .map(|session| &session.identifier)
        .collect();
    for adapter in &mut state.adapters {
        adapter
            .session_identifiers
            .retain(|claimed| known_session_identifiers.contains(claimed));
    }
}

pub(crate) fn stop(
    state: &mut NotchState,
    adapter_identifier: &AdapterIdentifier,
    reason: StopReason,
) {
    if let Some(adapter) = with_a_process(state, adapter_identifier) {
        adapter.status = AdapterStatus::Stopped(reason);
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
        forget_sessions(state, adapter_identifier);
    }
}

pub(crate) fn add(state: &mut NotchState, command_line: &str) {
    let Some(command) = AdapterCommand::parse(command_line) else {
        return;
    };
    let source = AdapterSource::Command(command);
    let is_configured = state
        .adapters
        .iter()
        .any(|adapter| adapter.source == source);
    if !is_configured {
        let adapter = mint(state, source);
        state.adapters.push(adapter);
    }
}

pub(crate) fn include(state: &mut NotchState, included: IncludedAdapter, arguments: Vec<String>) {
    let source = AdapterSource::Package {
        identifier: PackageIdentifier(included.name().to_owned()),
        arguments,
    };
    let Some(position) = state
        .adapters
        .iter()
        .position(|adapter| adapter.origin() == AdapterOrigin::Included(included))
    else {
        let adapter = mint(state, source);
        state.adapters.push(adapter);
        return;
    };
    let configured = &mut state.adapters[position];
    if configured.source == source || included != IncludedAdapter::Actions {
        if configured.status == AdapterStatus::Off {
            configured.status = AdapterStatus::Starting;
        }
        return;
    }
    let identifier = configured.identifier.clone();
    remove(state, &identifier);
    let adapter = mint(state, source);
    let position = position.min(state.adapters.len());
    state.adapters.insert(position, adapter);
}

pub(crate) fn exclude(state: &mut NotchState, included: IncludedAdapter) {
    let identifiers: Vec<AdapterIdentifier> = state
        .adapters
        .iter()
        .filter(|adapter| adapter.origin() == AdapterOrigin::Included(included))
        .map(|adapter| adapter.identifier.clone())
        .collect();
    for identifier in identifiers {
        remove(state, &identifier);
    }
}

fn mint(state: &mut NotchState, source: AdapterSource) -> Adapter {
    state.minted_adapter_count += 1;
    Adapter::new(
        state.minted_adapter_count,
        ConfiguredAdapter {
            source,
            is_enabled: true,
            acting_agents: Vec::new(),
        },
    )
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
    let is_still_known = |agent_identifier: &AgentIdentifier| {
        let is_announced_by_another = state
            .adapters
            .iter()
            .any(|adapter| adapter.agent_identifiers.contains(agent_identifier));
        let has_a_session = state
            .sessions
            .iter()
            .chain(&state.dismissed_sessions)
            .any(|session| &session.agent_identifier == agent_identifier);
        is_announced_by_another || has_a_session
    };
    let forgotten: Vec<&AgentIdentifier> = removed
        .agent_identifiers
        .iter()
        .filter(|agent_identifier| !is_still_known(agent_identifier))
        .collect();
    state
        .agents
        .retain(|agent| !forgotten.contains(&&agent.identifier));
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

pub(crate) fn forget_sessions(state: &mut NotchState, adapter_identifier: &AdapterIdentifier) {
    let Some(adapter) = find(state, adapter_identifier) else {
        return;
    };
    let claimed = std::mem::take(&mut adapter.session_identifiers);
    state
        .sessions
        .retain(|session| !claimed.contains(&session.identifier));
    state
        .dismissed_sessions
        .retain(|session| !claimed.contains(&session.identifier));
    state
        .requests
        .retain(|request| !claimed.contains(&request.session_identifier));
}
