use blossom_domain::session::SessionIdentifier;

use super::{AdapterIdentifier, StopReason};
use crate::event::Event;
use crate::state::NotchState;

pub const MOST_AGENTS: usize = 16;
pub(crate) const MOST_SESSIONS: usize = 128;
pub(crate) const MOST_PENDING_REQUESTS: usize = 32;

pub(crate) fn within_limits(
    state: &NotchState,
    adapter_identifier: &AdapterIdentifier,
    event: Event,
) -> Event {
    let claimed = state
        .adapters
        .iter()
        .find(|adapter| &adapter.identifier == adapter_identifier)
        .map(|adapter| adapter.session_identifiers.as_slice())
        .unwrap_or_default();
    let listed = || {
        state
            .sessions
            .iter()
            .filter(|session| claimed.contains(&session.identifier))
            .count()
    };
    let pending = || {
        state
            .requests
            .iter()
            .filter(|request| claimed.contains(&request.session_identifier))
            .count()
    };
    let is_one_request_too_many =
        matches!(event, Event::RequestRaised(_)) && pending() >= MOST_PENDING_REQUESTS;
    let is_one_session_too_many = lists_one_more(state, &event) && listed() >= MOST_SESSIONS;
    let refusal = if is_one_request_too_many {
        Some(StopReason::TooManyRequests)
    } else if is_one_session_too_many {
        Some(StopReason::TooManySessions)
    } else {
        None
    };
    match refusal {
        Some(reason) => Event::AdapterStopped {
            adapter_identifier: adapter_identifier.clone(),
            reason,
        },
        None => event,
    }
}

fn lists_one_more(state: &NotchState, event: &Event) -> bool {
    let is_dismissed = |session_identifier: &SessionIdentifier| {
        state
            .dismissed_sessions
            .iter()
            .any(|session| &session.identifier == session_identifier)
    };
    match event {
        Event::SessionStarted(session) => state.session(&session.identifier).is_none(),
        Event::SessionUpdated {
            session_identifier,
            status,
            ..
        } => !status.is_finished() && is_dismissed(session_identifier),
        Event::RequestRaised(request) => is_dismissed(&request.session_identifier),
        _ => false,
    }
}
