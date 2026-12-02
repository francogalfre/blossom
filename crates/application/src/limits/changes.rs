use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;
use blossom_domain::time::EpochMilliseconds;

use super::{AgentLimits, LimitWindow, LimitsReading, LimitsSource};
use crate::adapter::AdapterIdentifier;
use crate::state::NotchState;

pub(crate) fn withdraw(state: &mut NotchState, agent_identifier: &AgentIdentifier) {
    if let Some(agent) = find(state, agent_identifier) {
        agent.source = None;
    }
}

pub(crate) fn offer(
    state: &mut NotchState,
    agent_identifier: AgentIdentifier,
    source: LimitsSource,
) {
    match find(state, &agent_identifier) {
        Some(known) => known.source = Some(source),
        None => state
            .limits
            .push(AgentLimits::new(agent_identifier, source)),
    }
}

pub(crate) fn see(
    state: &mut NotchState,
    session_identifier: &SessionIdentifier,
    at: EpochMilliseconds,
    has_ended_a_turn: bool,
) {
    let Some(agent_identifier) = state
        .session(session_identifier)
        .map(|session| session.agent_identifier.clone())
    else {
        return;
    };
    if let Some(agent) = find(state, &agent_identifier) {
        agent.see(at, has_ended_a_turn);
    }
}

pub(crate) fn record(
    state: &mut NotchState,
    agent_identifier: &AgentIdentifier,
    reading: LimitsReading,
    at: EpochMilliseconds,
) -> Option<LimitWindow> {
    let threshold = state.preferences.limit_threshold.percent();
    find(state, agent_identifier)?.record(reading, at, threshold)
}

pub(crate) fn stop_reading(state: &mut NotchState, adapter_identifier: &AdapterIdentifier) {
    let Some(adapter) = state
        .adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
    else {
        return;
    };
    let agent_identifiers = adapter.agent_identifiers.clone();
    for agent in &mut state.limits {
        if agent_identifiers.contains(&agent.agent_identifier) {
            agent.is_reading = false;
        }
    }
}

fn find<'state>(
    state: &'state mut NotchState,
    agent_identifier: &AgentIdentifier,
) -> Option<&'state mut AgentLimits> {
    state
        .limits
        .iter_mut()
        .find(|agent| &agent.agent_identifier == agent_identifier)
}
