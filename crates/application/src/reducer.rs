use crate::event::Event;
use crate::intent::Intent;
use crate::state::NotchState;

pub fn reduce(mut state: NotchState, event: Event) -> NotchState {
    match event {
        Event::AgentAnnounced(agent) => {
            let known = state
                .agents
                .iter_mut()
                .find(|known| known.identifier == agent.identifier);
            match known {
                Some(known) => *known = agent,
                None => state.agents.push(agent),
            }
        }
        Event::SessionStarted(session) => {
            state
                .sessions
                .retain(|known| known.identifier != session.identifier);
            state.sessions.push(session);
        }
        Event::SessionUpdated {
            session_identifier,
            status,
        } => {
            let session = state
                .sessions
                .iter_mut()
                .find(|session| session.identifier == session_identifier);
            if let Some(session) = session {
                session.status = status;
            }
        }
        Event::RequestRaised(request) => state.requests.push(request),
        Event::IntentReceived(Intent::DismissFinishedSessions) => {
            state
                .sessions
                .retain(|session| !session.status.is_finished());
            let sessions = &state.sessions;
            state.requests.retain(|request| {
                sessions
                    .iter()
                    .any(|session| session.identifier == request.session_identifier)
            });
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
    use blossom_domain::priority::Priority;
    use blossom_domain::request::{PermissionRequest, Request, RequestIdentifier, RequestKind};
    use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

    use super::*;
    use crate::state::Ear;

    #[test]
    fn a_started_session_puts_its_agent_in_the_ear() {
        let state = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::AgentAnnounced(agent("borealis")),
            Event::SessionStarted(session("first", "borealis")),
        ]);

        let ear = Ear::from(&state);

        assert_eq!(ear.tiles, [agent("borealis")]);
        assert_eq!(ear.overflow_count, 0);
        assert_eq!(ear.priority, Priority::Routine);
    }

    #[test]
    fn the_most_urgent_thing_decides_the_priority() {
        let finished = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Completed,
            },
        ]);
        assert_eq!(Ear::from(&finished).priority, Priority::Done);

        let waiting = reduce(finished, Event::RequestRaised(request("second")));
        assert_eq!(Ear::from(&waiting).priority, Priority::NeedsYou);
    }

    #[test]
    fn dismissing_keeps_the_sessions_still_working() {
        let state = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::AgentAnnounced(agent("borealis")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "borealis")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Failed,
            },
            Event::IntentReceived(Intent::DismissFinishedSessions),
        ]);

        assert_eq!(state.sessions, [session("second", "borealis")]);
        assert_eq!(Ear::from(&state).tiles, [agent("borealis")]);
    }

    fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
        events.into_iter().fold(NotchState::default(), reduce)
    }

    fn agent(identifier: &str) -> AgentIdentity {
        let color = Color {
            red: 0,
            green: 0,
            blue: 0,
        };
        AgentIdentity {
            identifier: AgentIdentifier(identifier.to_owned()),
            display_name: identifier.to_owned(),
            appearance: AgentAppearance {
                background: color,
                foreground: color,
            },
        }
    }

    fn session(identifier: &str, agent_identifier: &str) -> Session {
        Session {
            identifier: SessionIdentifier(identifier.to_owned()),
            agent_identifier: AgentIdentifier(agent_identifier.to_owned()),
            status: SessionStatus::Working,
        }
    }

    fn request(session_identifier: &str) -> Request {
        Request {
            identifier: RequestIdentifier("request".to_owned()),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            kind: RequestKind::Permission(PermissionRequest {
                description: "run the tests".to_owned(),
            }),
        }
    }
}
