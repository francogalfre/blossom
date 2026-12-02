use std::time::Duration;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::time::EpochMilliseconds;

use super::{AgentLimits, LimitsSource};
use crate::adapter::AdapterStatus;
use crate::state::{NotchState, PanelForm};

const SHOWN_INTERVAL: Duration = Duration::from_secs(60);
const AWAITED_INTERVAL: Duration = Duration::from_secs(5 * 60);
const QUIET: Duration = Duration::from_secs(60 * 60);
const RETRIES: [Duration; 3] = [
    Duration::from_secs(5 * 60),
    Duration::from_secs(15 * 60),
    Duration::from_secs(30 * 60),
];

pub fn next_alarm(state: &NotchState) -> Option<EpochMilliseconds> {
    state
        .limits
        .iter()
        .filter_map(|agent| due_at(state, agent))
        .min_by_key(|due| due.0)
}

pub fn limit_reads(previous: &NotchState, state: &NotchState) -> Vec<AgentIdentifier> {
    state
        .limits
        .iter()
        .filter(|agent| agent.is_reading)
        .filter(|agent| {
            !previous.limits.iter().any(|before| {
                before.agent_identifier == agent.agent_identifier
                    && before.is_reading
                    && before.asked_at == agent.asked_at
            })
        })
        .map(|agent| agent.agent_identifier.clone())
        .collect()
}

pub(crate) fn ask_what_is_due(state: &mut NotchState, at: EpochMilliseconds) {
    let due: Vec<AgentIdentifier> = state
        .limits
        .iter()
        .filter(|agent| due_at(state, agent).is_some_and(|due| due.0 <= at.0))
        .map(|agent| agent.agent_identifier.clone())
        .collect();
    for agent in &mut state.limits {
        if due.contains(&agent.agent_identifier) {
            agent.ask(at);
        }
    }
}

fn due_at(state: &NotchState, agent: &AgentLimits) -> Option<EpochMilliseconds> {
    let is_allowed = match agent.source {
        Some(LimitsSource::Files) => true,
        Some(LimitsSource::Command) => state.preferences.asks_command_lines_for_limits,
        None => false,
    };
    let is_reachable = state.adapters.iter().any(|adapter| {
        adapter.status == AdapterStatus::Running
            && adapter.agent_identifiers.contains(&agent.agent_identifier)
    });
    if agent.is_reading || agent.is_unavailable || !is_allowed || !is_reachable {
        return None;
    }
    let has_sessions = state
        .sessions
        .iter()
        .any(|session| session.agent_identifier == agent.agent_identifier);
    let interval = if is_shown(state, &agent.agent_identifier) {
        SHOWN_INTERVAL
    } else if agent.has_ended_a_turn && state.preferences.limit_threshold.percent().is_some() {
        AWAITED_INTERVAL
    } else {
        return None;
    };
    let after = |pause| agent.asked_at.map_or(0, |asked| later(asked, pause));
    let retry = agent
        .failures
        .checked_sub(1)
        .map_or(0, |failed| after(RETRIES[failed.min(RETRIES.len() - 1)]));
    let due = after(interval).max(retry);
    let is_quiet = !has_sessions && agent.seen_at.is_none_or(|seen| due >= later(seen, QUIET));
    (!is_quiet).then_some(EpochMilliseconds(due))
}

fn later(at: EpochMilliseconds, pause: Duration) -> u64 {
    at.0.saturating_add(u64::try_from(pause.as_millis()).unwrap_or(u64::MAX))
}

fn is_shown(state: &NotchState, agent_identifier: &AgentIdentifier) -> bool {
    match &state.panel {
        Some(PanelForm::Peek) => state
            .sessions
            .iter()
            .any(|session| &session.agent_identifier == agent_identifier),
        Some(PanelForm::Detail(session_identifier)) => state
            .session(session_identifier)
            .is_some_and(|session| &session.agent_identifier == agent_identifier),
        _ => false,
    }
}
