use blossom_domain::session::SessionIdentifier;

use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, Panel};
use crate::signal::Signal;
use crate::state::{Ear, NotchState, PanelForm, PendingRequest, Toast, ToastIdentifier, ToastKind};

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
            let has_changed = session.is_some_and(|session| {
                let has_changed = session.status != status;
                session.status = status;
                has_changed
            });
            if has_changed && let Some(kind) = ToastKind::of_status(status) {
                queue_toast(&mut state, session_identifier, kind);
            }
        }
        Event::SessionClosed(session_identifier) => {
            state
                .sessions
                .retain(|session| session.identifier != session_identifier);
            state
                .requests
                .retain(|request| request.session_identifier != session_identifier);
        }
        Event::RequestRaised(request) => {
            if state.session(&request.session_identifier).is_some() {
                let opens_the_panel =
                    state.panel.is_none() && PendingRequest::project(&state, &request).is_some();
                if opens_the_panel {
                    state.shown_request = Some(request.identifier.clone());
                    state.panel = Some(PanelForm::Request);
                    state.has_panel_opened_by_itself = true;
                }
                state.requests.push(request);
            }
        }
        Event::RequestWithdrawn(request_identifier) => {
            state
                .requests
                .retain(|request| request.identifier != request_identifier);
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
        Event::IntentReceived(Intent::ChangePreference(change)) => {
            state.preferences.apply(change);
        }
        Event::IntentReceived(Intent::EngagePointer) => {
            if state.panel.is_none() && state.shown_request.is_some() {
                state.panel = Some(PanelForm::Request);
            }
        }
        Event::IntentReceived(Intent::RestPointer) => {
            let is_on_the_ear = matches!(Mode::from(&state), Mode::Idle | Mode::Live(_))
                && !Ear::from(&state).tiles.is_empty();
            if is_on_the_ear && state.shown_request.is_none() {
                state.panel = Some(PanelForm::Peek);
            }
        }
        Event::IntentReceived(Intent::MovePointerAway) => {
            if matches!(state.panel, Some(PanelForm::Peek | PanelForm::Detail(_))) {
                state.panel = state.shown_request.is_some().then_some(PanelForm::Request);
                state.has_panel_opened_by_itself = true;
            }
        }
        Event::IntentReceived(Intent::ShowNextRequest) => {
            if let Some(Panel::Request(shown)) = Panel::open(&state)
                && let Some(next) = shown.next
            {
                state.shown_request = Some(next.identifier);
            }
        }
        Event::IntentReceived(Intent::PutOffRequest) => {
            if state.panel == Some(PanelForm::Request) {
                state.panel = None;
            }
        }
        Event::IntentReceived(Intent::OpenSession(session_identifier)) => {
            if state.panel == Some(PanelForm::Peek) && state.session(&session_identifier).is_some()
            {
                let request = PendingRequest::all(&state)
                    .into_iter()
                    .find(|request| request.session_identifier == session_identifier);
                match request {
                    Some(request) => {
                        state.shown_request = Some(request.identifier);
                        state.panel = Some(PanelForm::Request);
                        state.has_panel_opened_by_itself = false;
                    }
                    None => state.panel = Some(PanelForm::Detail(session_identifier)),
                }
            }
        }
        Event::SignalReceived(Signal::ToastElapsed(toast_identifier)) => {
            let is_first = state
                .toasts
                .first()
                .is_some_and(|toast| toast.identifier == toast_identifier);
            if is_first {
                state.toasts.remove(0);
            }
        }
        Event::SignalReceived(Signal::FullScreenChanged { is_in_front }) => {
            state.is_full_screen_application_in_front = is_in_front;
        }
    }
    settle(state)
}

fn queue_toast(state: &mut NotchState, session_identifier: SessionIdentifier, kind: ToastKind) {
    let has_a_known_agent = state
        .session(&session_identifier)
        .is_some_and(|session| state.agent_of(session).is_some());
    if has_a_known_agent {
        state.issued_toast_count += 1;
        state.toasts.push(Toast {
            identifier: ToastIdentifier(state.issued_toast_count),
            session_identifier,
            kind,
        });
    }
}

fn settle(mut state: NotchState) -> NotchState {
    let pending = PendingRequest::all(&state);
    let is_shown_request_pending = pending
        .iter()
        .any(|request| Some(&request.identifier) == state.shown_request.as_ref());
    if !is_shown_request_pending {
        state.shown_request = pending.first().map(|request| request.identifier.clone());
    }

    let is_concealed = state.is_concealed();
    let toasts = std::mem::take(&mut state.toasts);
    state.toasts = toasts
        .into_iter()
        .filter(|toast| !is_concealed && is_still_true(&state, toast))
        .collect();

    let has_an_ear = !Ear::from(&state).tiles.is_empty();
    state.panel = state.panel.take().and_then(|form| match form {
        _ if is_concealed => None,
        PanelForm::Request => state.shown_request.is_some().then_some(form),
        PanelForm::Detail(ref session_identifier)
            if state.session(session_identifier).is_some() =>
        {
            Some(form)
        }
        PanelForm::Peek | PanelForm::Detail(_) => has_an_ear.then_some(PanelForm::Peek),
    });
    state.has_panel_opened_by_itself =
        state.has_panel_opened_by_itself && state.panel == Some(PanelForm::Request);
    state
}

fn is_still_true(state: &NotchState, toast: &Toast) -> bool {
    let is_said_by_a_request = toast.kind == ToastKind::NeedsYou
        && state
            .requests
            .iter()
            .any(|request| request.session_identifier == toast.session_identifier);
    let status = state
        .session(&toast.session_identifier)
        .map(|session| session.status);
    !is_said_by_a_request && status.and_then(ToastKind::of_status) == Some(toast.kind)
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
    use crate::outcome::{Outcome, outcomes};
    use crate::preferences::{Accent, PreferenceChange, Preferences, Scheme, Screen, Shortcut};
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
    fn a_request_from_an_unknown_session_is_cancelled() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
        ]);
        let raised = Event::RequestRaised(request("tests", "unknown"));

        let unchanged = reduce(working.clone(), raised.clone());

        assert_eq!(unchanged, working);
        assert_eq!(
            outcomes(&working.requests, &raised, &unchanged),
            [cancelled("tests")]
        );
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
    fn dismissing_a_finished_session_cancels_its_request() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "second")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Failed,
            },
        ]);
        let dismissal = Event::IntentReceived(Intent::DismissFinishedSessions);

        let dismissed = reduce(waiting.clone(), dismissal.clone());

        assert_eq!(dismissed.requests, [request("deploy", "second")]);
        assert_eq!(
            outcomes(&waiting.requests, &dismissal, &dismissed),
            [cancelled("tests")]
        );
    }

    #[test]
    fn a_waiting_session_needs_you_and_survives_a_dismissal() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Waiting,
            },
        ]);
        assert_eq!(Ear::from(&waiting).priority, Priority::NeedsYou);

        let dismissed = reduce(
            waiting.clone(),
            Event::IntentReceived(Intent::DismissFinishedSessions),
        );
        assert_eq!(dismissed, waiting);

        let resumed = reduce(
            dismissed,
            Event::SessionUpdated {
                session_identifier: SessionIdentifier("first".to_owned()),
                status: SessionStatus::Working,
            },
        );
        assert_eq!(Ear::from(&resumed).priority, Priority::Routine);
    }

    #[test]
    fn a_closed_session_leaves_at_once_and_cancels_its_request() {
        let pending = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::SessionStarted(session("second", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "second")),
        ]);
        let closing = Event::SessionClosed(SessionIdentifier("first".to_owned()));

        let closed = reduce(pending.clone(), closing.clone());

        assert_eq!(closed.sessions, [session("second", "aurora")]);
        assert_eq!(closed.requests, [request("deploy", "second")]);
        assert_eq!(
            outcomes(&pending.requests, &closing, &closed),
            [cancelled("tests")]
        );
    }

    #[test]
    fn closing_an_unknown_session_changes_nothing() {
        let pending = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
        ]);
        let closing = Event::SessionClosed(SessionIdentifier("unknown".to_owned()));

        let unchanged = reduce(pending.clone(), closing.clone());

        assert_eq!(unchanged, pending);
        assert!(outcomes(&pending.requests, &closing, &unchanged).is_empty());
    }

    #[test]
    fn a_withdrawn_request_leaves_the_state() {
        let waiting = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
            Event::RequestRaised(request("deploy", "first")),
        ]);

        let withdrawal = Event::RequestWithdrawn(RequestIdentifier("tests".to_owned()));

        let withdrawn = reduce(waiting.clone(), withdrawal.clone());

        assert_eq!(withdrawn.requests, [request("deploy", "first")]);
        assert_eq!(withdrawn.sessions, [session("first", "aurora")]);
        assert_eq!(
            outcomes(&waiting.requests, &withdrawal, &withdrawn),
            [cancelled("tests")]
        );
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
            let ignored = Event::IntentReceived(ignored);
            let unchanged = reduce(waiting.clone(), ignored.clone());
            assert_eq!(unchanged, waiting);
            assert!(outcomes(&waiting.requests, &ignored, &unchanged).is_empty());
        }

        let resolution = Event::IntentReceived(resolve("tests", "allow"));
        let resolved = reduce(waiting.clone(), resolution.clone());
        assert_eq!(resolved.requests, [request("deploy", "first")]);
        assert_eq!(Ear::from(&resolved).priority, Priority::NeedsYou);
        assert_eq!(
            outcomes(&waiting.requests, &resolution, &resolved),
            [(
                RequestIdentifier("tests".to_owned()),
                Outcome::Selected(PermissionOptionIdentifier("allow".to_owned()))
            )]
        );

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
                session_identifier: SessionIdentifier("second".to_owned()),
                agent: agent("borealis"),
                description: "run the tests".to_owned(),
                options: vec![allow_option()],
            }]
        );
    }

    #[test]
    fn the_preferences_start_at_the_defaults_of_the_specification() {
        assert_eq!(
            NotchState::default().preferences,
            Preferences {
                opens_at_login: true,
                screen: Screen::BuiltIn,
                hides_in_full_screen: true,
                hides_until_needed: false,
                scheme: Scheme::System,
                accent: Accent::Bloom,
                plays_needs_you_sound: true,
                plays_failed_sound: true,
                plays_done_sound: false,
                plays_haptics: true,
                command_shortcut: Shortcut {
                    key: "Space".to_owned(),
                    holds_command: false,
                    holds_control: false,
                    holds_option: true,
                    holds_shift: false,
                },
                checks_for_updates: false,
            }
        );
    }

    #[test]
    fn changing_a_preference_leaves_everything_else_as_it_was() {
        let working = apply([
            Event::AgentAnnounced(agent("aurora")),
            Event::SessionStarted(session("first", "aurora")),
            Event::RequestRaised(request("tests", "first")),
        ]);
        let change = Event::IntentReceived(Intent::ChangePreference(PreferenceChange::Scheme(
            Scheme::Dark,
        )));

        let changed = reduce(working.clone(), change.clone());

        assert_eq!(
            changed,
            NotchState {
                preferences: Preferences {
                    scheme: Scheme::Dark,
                    ..Preferences::default()
                },
                ..working.clone()
            }
        );
        assert!(outcomes(&working.requests, &change, &changed).is_empty());
    }

    #[test]
    fn every_change_sets_its_own_preference() {
        let changed = apply(
            [
                PreferenceChange::OpensAtLogin(false),
                PreferenceChange::Screen(Screen::Main),
                PreferenceChange::HidesInFullScreen(false),
                PreferenceChange::HidesUntilNeeded(true),
                PreferenceChange::Scheme(Scheme::Light),
                PreferenceChange::Accent(Accent::Graphite),
                PreferenceChange::PlaysNeedsYouSound(false),
                PreferenceChange::PlaysFailedSound(false),
                PreferenceChange::PlaysDoneSound(true),
                PreferenceChange::PlaysHaptics(false),
                PreferenceChange::CommandShortcut(command_and_shift_with_k()),
                PreferenceChange::ChecksForUpdates(true),
            ]
            .map(|change| Event::IntentReceived(Intent::ChangePreference(change))),
        );

        assert_eq!(
            changed.preferences,
            Preferences {
                opens_at_login: false,
                screen: Screen::Main,
                hides_in_full_screen: false,
                hides_until_needed: true,
                scheme: Scheme::Light,
                accent: Accent::Graphite,
                plays_needs_you_sound: false,
                plays_failed_sound: false,
                plays_done_sound: true,
                plays_haptics: false,
                command_shortcut: command_and_shift_with_k(),
                checks_for_updates: true,
            }
        );
    }

    fn command_and_shift_with_k() -> Shortcut {
        Shortcut {
            key: "K".to_owned(),
            holds_command: true,
            holds_control: false,
            holds_option: false,
            holds_shift: true,
        }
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
            logo: None,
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

    fn cancelled(request_identifier: &str) -> (RequestIdentifier, Outcome) {
        (
            RequestIdentifier(request_identifier.to_owned()),
            Outcome::Cancelled,
        )
    }
}
