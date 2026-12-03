mod read;
#[cfg(test)]
mod tests;

pub use read::ChangesRead;

use std::sync::Arc;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::{Changes, SessionIdentifier};

use crate::adapter::AdapterIdentifier;
use crate::state::NotchState;

pub fn change_reads(previous: &NotchState, current: &NotchState) -> Vec<ChangesRead> {
    if !current.preferences.shows_what_sessions_changed {
        return Vec::new();
    }
    current
        .sessions
        .iter()
        .filter(|session| session.status.is_finished())
        .filter(|session| current.change_readers.contains(&session.agent_identifier))
        .filter(|session| {
            previous
                .session(&session.identifier)
                .is_none_or(|before| !before.status.is_finished())
        })
        .map(|session| ChangesRead {
            session_identifier: session.identifier.clone(),
            since: session.turn_began,
        })
        .collect()
}

pub(crate) fn offer(state: &mut NotchState, agent_identifier: AgentIdentifier) {
    if !state.change_readers.contains(&agent_identifier) {
        state.change_readers.push(agent_identifier);
    }
}

pub(crate) fn withdraw(state: &mut NotchState, adapter_identifier: &AdapterIdentifier) {
    let Some(adapter) = state
        .adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
    else {
        return;
    };
    let agent_identifiers = adapter.agent_identifiers.clone();
    state
        .change_readers
        .retain(|agent_identifier| !agent_identifiers.contains(agent_identifier));
}

pub(crate) fn record(
    state: &mut NotchState,
    session_identifier: &SessionIdentifier,
    changes: Option<Changes>,
) {
    let shows_them = state.preferences.shows_what_sessions_changed;
    if let Some(session) = state.known_session_mut(session_identifier)
        && session.status.is_finished()
    {
        session.changes = changes.filter(|changes| shows_them && !changes.is_empty());
    }
}

pub(crate) fn forget_unless_the_preferences_allow(state: &mut NotchState) {
    if state.preferences.shows_what_sessions_changed {
        return;
    }
    for session in state
        .sessions
        .iter_mut()
        .chain(&mut state.dismissed_sessions)
    {
        if session.changes.is_some() {
            Arc::make_mut(session).changes = None;
        }
    }
}
