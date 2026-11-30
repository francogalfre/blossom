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
        Event::RequestRaised(request) => {
            let is_from_a_known_session = state
                .sessions
                .iter()
                .any(|session| session.identifier == request.session_identifier);
            if is_from_a_known_session {
                state.requests.push(request);
            }
        }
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
        Event::IntentReceived(Intent::ResolveRequest {
            request_identifier,
            option_identifier,
        }) => {
            state.requests.retain(|request| {
                request.identifier != request_identifier || !request.offers(&option_identifier)
            });
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
    use blossom_domain::priority::Priority;
    use blossom_domain::request::{
        PermissionOption, PermissionOptionIdentifier, PermissionOptionKind, PermissionRequest,
        Request, RequestIdentifier, RequestKind,
    };
    use blossom_domain::session::{Session, SessionIdentifier, SessionStatus};

    use super::*;
    use crate::state::{Ear, PendingRequest};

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

        let waiting = reduce(finished, Event::RequestRaised(request("tests", "second")));
        assert_eq!(Ear::from(&waiting).priority, Priority::NeedsYou);
    }

    #[test]
    fn a_request_from_an_unknown_session_is_ignored() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
        ]);

        let unchanged = reduce(
            working.clone(),
            Event::RequestRaised(request("tests", "unknown")),
        );

        assert_eq!(unchanged, working);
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

    #[test]
    fn resolving_a_request_takes_an_option_the_agent_offered() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "first")),
        ]);

        for ignored in [resolve("tests", "postpone"), resolve("unknown", "allow")] {
            let unchanged = reduce(waiting.clone(), Event::IntentReceived(ignored));
            assert_eq!(unchanged, waiting);
        }

        let resolved = reduce(waiting, Event::IntentReceived(resolve("tests", "allow")));
        assert_eq!(resolved.requests, [request("deploy", "first")]);
        assert_eq!(Ear::from(&resolved).priority, Priority::NeedsYou);

        let settled = reduce(resolved, Event::IntentReceived(resolve("deploy", "allow")));
        assert!(settled.requests.is_empty());
        assert_eq!(Ear::from(&settled).priority, Priority::Routine);
    }

    #[test]
    fn a_pending_request_names_the_agent_that_asked() {
        let state = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::AgentAnnounced(agent("borealis")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "borealis")),
            Event::RequestRaised(request("tests", "second")),
        ]);

        assert_eq!(
            PendingRequest::all(&state),
            [PendingRequest {
                identifier: RequestIdentifier("tests".to_owned()),
                agent: agent("borealis"),
                description: "run the tests".to_owned(),
                options: vec![allow_option()],
            }]
        );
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

    fn request(identifier: &str, session_identifier: &str) -> Request {
        Request {
            identifier: RequestIdentifier(identifier.to_owned()),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            kind: RequestKind::Permission(PermissionRequest {
                description: "run the tests".to_owned(),
                options: vec![allow_option()],
            }),
        }
    }

    fn allow_option() -> PermissionOption {
        PermissionOption {
            identifier: PermissionOptionIdentifier("allow".to_owned()),
            name: "Allow".to_owned(),
            kind: PermissionOptionKind::AllowOnce,
        }
    }

    fn resolve(request_identifier: &str, option_identifier: &str) -> Intent {
        Intent::ResolveRequest {
            request_identifier: RequestIdentifier(request_identifier.to_owned()),
            option_identifier: PermissionOptionIdentifier(option_identifier.to_owned()),
        }
    }
}
