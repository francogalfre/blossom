use blossom_domain::session::{Session, Terminal};

use crate::event::Event;
use crate::intent::Intent;
use crate::state::NotchState;

pub(crate) fn can_jump_to_the_terminal_of(session: &Session) -> bool {
    session
        .terminal
        .as_ref()
        .is_some_and(|terminal| terminal.bundle_identifier.is_some())
}

pub(crate) fn terminal_to_jump_to(event: &Event, state: &NotchState) -> Option<Terminal> {
    let Event::IntentReceived(Intent::JumpToTerminal(session_identifier)) = event else {
        return None;
    };
    let session = state.session(session_identifier)?;
    can_jump_to_the_terminal_of(session)
        .then(|| session.terminal.as_deref().cloned())
        .flatten()
}

#[cfg(test)]
mod tests {
    use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
    use blossom_domain::session::{Output, SessionIdentifier, SessionStatus};
    use blossom_domain::time::EpochMilliseconds;

    use super::*;
    use crate::diagnostic::{DiagnosticContext, diagnostic};
    use crate::mode::{Mode, Peek, SessionDetail};
    use crate::reducer::reduce;

    #[test]
    fn a_session_takes_the_terminal_its_adapter_placed_it_in() {
        let placed = placed_in(terminal(Some("com.apple.Terminal")));

        assert_eq!(
            placed.sessions[0].terminal.as_deref(),
            Some(&terminal(Some("com.apple.Terminal")))
        );
    }

    #[test]
    fn a_jump_goes_to_a_terminal_whose_application_is_known_and_nowhere_else() {
        let known = placed_in(terminal(Some("com.apple.Terminal")));
        let unknown = placed_in(terminal(None));
        let jump = |session: &str| {
            Event::IntentReceived(Intent::JumpToTerminal(SessionIdentifier(
                session.to_owned(),
            )))
        };
        let closed = Event::SessionClosed(SessionIdentifier("first".to_owned()));

        assert_eq!(
            terminal_to_jump_to(&jump("first"), &known),
            Some(terminal(Some("com.apple.Terminal")))
        );
        assert_eq!(terminal_to_jump_to(&jump("other"), &known), None);
        assert_eq!(terminal_to_jump_to(&jump("first"), &unknown), None);
        assert_eq!(terminal_to_jump_to(&closed, &known), None);
    }

    #[test]
    fn the_detail_of_a_session_says_whether_it_can_jump_to_its_terminal() {
        let can_jump = |terminal: Terminal| {
            SessionDetail::project(&placed_in(terminal), &SessionIdentifier("first".to_owned()))
                .map(|detail| detail.can_jump_to_terminal)
        };

        assert_eq!(can_jump(terminal(Some("com.apple.Terminal"))), Some(true));
        assert_eq!(can_jump(terminal(None)), Some(false));
    }

    #[test]
    fn the_terminal_of_a_session_is_shown_nowhere_and_never_reaches_a_diagnostic() {
        let placed = placed_in(Terminal {
            tmux_socket: Some("/private/tmp/tmux-501/default".to_owned()),
            ..terminal(Some("com.apple.Terminal"))
        });
        let shown = format!(
            "{:?} {:?} {}",
            Mode::from(&placed),
            Peek::project(&placed),
            diagnostic(&placed, &context()),
        );

        for captured in ["ttys004", "tmux-501", "com.apple.Terminal"] {
            assert!(!shown.contains(captured), "{captured} in {shown}");
        }
    }

    fn placed_in(terminal: Terminal) -> NotchState {
        [
            Event::AgentAnnounced(agent()),
            Event::SessionStarted(session()),
            Event::SessionPlaced {
                session_identifier: SessionIdentifier("first".to_owned()),
                terminal,
            },
        ]
        .into_iter()
        .fold(NotchState::default(), reduce)
    }

    fn terminal(bundle_identifier: Option<&str>) -> Terminal {
        Terminal {
            device: Some("/dev/ttys004".to_owned()),
            bundle_identifier: bundle_identifier.map(str::to_owned),
            ..Terminal::default()
        }
    }

    fn agent() -> AgentIdentity {
        let color = Color {
            red: 0,
            green: 0,
            blue: 0,
        };
        AgentIdentity {
            identifier: AgentIdentifier("aurora".to_owned()),
            display_name: "Aurora".to_owned(),
            appearance: AgentAppearance {
                background: color,
                foreground: color,
            },
            logo: None,
        }
    }

    fn session() -> Session {
        Session {
            identifier: SessionIdentifier("first".to_owned()),
            agent_identifier: AgentIdentifier("aurora".to_owned()),
            status: SessionStatus::Working,
            title: None,
            branch: None,
            project: None,
            reason: None,
            since: EpochMilliseconds(0),
            turn_began: EpochMilliseconds(0),
            activity: None,
            stages: Vec::new(),
            web_address: None,
            terminal: None,
            context: Vec::new(),
            given_title: None,
            running_subagents: 0,
            steps: Vec::new(),
            output: Output::default(),
        }
    }

    fn context() -> DiagnosticContext {
        DiagnosticContext {
            identity: "Blossom".to_owned(),
            version: "0.1.0".to_owned(),
            commit: "072a809bf13f".to_owned(),
            system_version: "26.3.0".to_owned(),
            model: "Mac15,6".to_owned(),
        }
    }
}
