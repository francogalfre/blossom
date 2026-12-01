use super::{AdapterIdentifier, StopReason};
use crate::event::Event;
use crate::state::NotchState;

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
    let refusal = match &event {
        Event::SessionStarted(session) if !claimed.contains(&session.identifier) => {
            (claimed.len() >= MOST_SESSIONS).then_some(StopReason::TooManySessions)
        }
        Event::RequestRaised(_) => {
            let pending = state
                .requests
                .iter()
                .filter(|request| claimed.contains(&request.session_identifier))
                .count();
            (pending >= MOST_PENDING_REQUESTS).then_some(StopReason::TooManyRequests)
        }
        _ => None,
    };
    match refusal {
        Some(reason) => Event::AdapterStopped {
            adapter_identifier: adapter_identifier.clone(),
            reason,
        },
        None => event,
    }
}
