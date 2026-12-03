use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus, Terminal};
use blossom_domain::time::EpochMilliseconds;

use super::*;
use crate::diagnostic::{DiagnosticContext, diagnostic};
use crate::mode::{Mode, Peek, SessionDetail};
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::{PanelForm, ToastKind};

const TMUX_SOCKET: &str = "/private/tmp/tmux-501/default";
const ITERM_IDENTIFIER: &str = "6F0E5C1A-2B3D-4E5F-8A9B-0C1D2E3F4A5B";

#[test]
fn a_session_takes_the_terminal_its_adapter_placed_it_in() {
    let placed = placed_in(terminal(Some("com.apple.Terminal")));

    assert_eq!(
        placed.sessions[0].terminal.as_deref(),
        Some(&terminal(Some("com.apple.Terminal")))
    );
}

#[test]
fn a_jump_goes_only_where_the_terminal_of_its_session_leads() {
    let known = placed_in(terminal(Some("com.apple.Terminal")));
    let unknown = placed_in(terminal(None));
    let closed = Event::SessionClosed(SessionIdentifier("first".to_owned()));

    assert_eq!(
        plan_to_jump(&jump("first"), &known),
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![
                tab(JumpDevice::Session("/dev/ttys004".to_owned())),
                application("com.apple.Terminal"),
            ],
        })
    );
    assert_eq!(plan_to_jump(&jump("other"), &known), None);
    assert_eq!(plan_to_jump(&jump("first"), &unknown), None);
    assert_eq!(plan_to_jump(&closed, &known), None);
}

#[test]
fn iterm2_selects_the_session_by_its_device_and_its_unique_identifier() {
    let plan = JumpPlan::of(&Terminal {
        program: Some("iTerm.app".to_owned()),
        iterm_session: Some(format!("w0t1p0:{ITERM_IDENTIFIER}")),
        ..terminal(Some("com.googlecode.iterm2"))
    });

    assert_eq!(
        plan,
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![
                JumpTarget::ItermSession {
                    device: JumpDevice::Session("/dev/ttys004".to_owned()),
                    unique_identifier: Some(ITERM_IDENTIFIER.to_owned()),
                },
                application("com.googlecode.iterm2"),
            ],
        })
    );
}

#[test]
fn tmux_inside_iterm2_moves_its_client_first_and_then_selects_the_tab_of_that_client() {
    let plan = JumpPlan::of(&Terminal {
        device: Some("/dev/ttys007".to_owned()),
        program: Some("tmux".to_owned()),
        bundle_identifier: Some("com.googlecode.iterm2".to_owned()),
        iterm_session: Some(format!("w0t1p0:{ITERM_IDENTIFIER}")),
        tmux_socket: Some(TMUX_SOCKET.to_owned()),
        tmux_pane: Some("%3".to_owned()),
        ..Terminal::default()
    });

    assert_eq!(
        plan,
        Some(JumpPlan {
            steps: vec![tmux("%3")],
            targets: vec![
                JumpTarget::ItermSession {
                    device: JumpDevice::TmuxClient,
                    unique_identifier: None,
                },
                application("com.googlecode.iterm2"),
            ],
        })
    );
}

#[test]
fn tmux_inside_terminal_selects_the_tab_of_its_client() {
    let plan = JumpPlan::of(&Terminal {
        tmux_socket: Some(TMUX_SOCKET.to_owned()),
        tmux_pane: Some("%12".to_owned()),
        ..terminal(Some("com.apple.Terminal"))
    });

    assert_eq!(
        plan,
        Some(JumpPlan {
            steps: vec![tmux("%12")],
            targets: vec![
                tab(JumpDevice::TmuxClient),
                application("com.apple.Terminal")
            ],
        })
    );
}

#[test]
fn zellij_inside_ghostty_focuses_its_pane_and_brings_ghostty_forward() {
    let plan = JumpPlan::of(&Terminal {
        program: Some("ghostty".to_owned()),
        zellij_session: Some("quiet-river".to_owned()),
        zellij_pane: Some("2".to_owned()),
        ..terminal(Some("com.mitchellh.ghostty"))
    });

    assert_eq!(
        plan,
        Some(JumpPlan {
            steps: vec![PaneStep::Zellij {
                session: "quiet-river".to_owned(),
                pane: "2".to_owned(),
            }],
            targets: vec![application("com.mitchellh.ghostty")],
        })
    );
}

#[test]
fn ghostty_focuses_the_terminal_of_the_device_even_when_only_its_program_is_known() {
    let plan = JumpPlan::of(&Terminal {
        program: Some("ghostty".to_owned()),
        ..terminal(None)
    });

    assert_eq!(
        plan,
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![
                JumpTarget::GhosttyTerminal {
                    device: JumpDevice::Session("/dev/ttys004".to_owned()),
                },
                application("com.mitchellh.ghostty"),
            ],
        })
    );
}

#[test]
fn wezterm_and_kitty_focus_their_own_pane_and_then_bring_the_application_forward() {
    let wezterm = JumpPlan::of(&Terminal {
        program: Some("WezTerm".to_owned()),
        wezterm_socket: Some("/Users/you/.local/share/wezterm/gui-sock-81".to_owned()),
        wezterm_pane: Some("4".to_owned()),
        ..terminal(None)
    });
    let kitty = JumpPlan::of(&Terminal {
        kitty_socket: Some("/tmp/kitty-81".to_owned()),
        kitty_window: Some("1".to_owned()),
        ..terminal(None)
    });
    let kitty_without_its_socket = JumpPlan::of(&Terminal {
        kitty_window: Some("1".to_owned()),
        ..terminal(None)
    });

    assert_eq!(
        wezterm,
        Some(JumpPlan {
            steps: vec![PaneStep::Wezterm {
                socket: Some("/Users/you/.local/share/wezterm/gui-sock-81".to_owned()),
                pane: "4".to_owned(),
            }],
            targets: vec![application("com.github.wez.wezterm")],
        })
    );
    assert_eq!(
        kitty,
        Some(JumpPlan {
            steps: vec![PaneStep::Kitty {
                socket: "/tmp/kitty-81".to_owned(),
                window: "1".to_owned(),
            }],
            targets: vec![application("net.kovidgoyal.kitty")],
        })
    );
    assert_eq!(
        kitty_without_its_socket,
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![application("net.kovidgoyal.kitty")],
        })
    );
}

#[test]
fn an_editor_opens_the_folder_of_the_agent_before_it_only_comes_forward() {
    for editor in [
        "com.microsoft.VSCode",
        "com.todesktop.230313mzl4w4u92",
        "com.exafunction.windsurf",
        "com.google.antigravity",
    ] {
        let plan = JumpPlan::of(&Terminal {
            processes: vec![4821, 4790],
            program: Some("vscode".to_owned()),
            ..terminal(Some(editor))
        });

        assert_eq!(
            plan,
            Some(JumpPlan {
                steps: Vec::new(),
                targets: vec![
                    JumpTarget::Folder {
                        bundle_identifier: editor.to_owned(),
                        process: 4821,
                        device: "/dev/ttys004".to_owned(),
                    },
                    application(editor),
                ],
            }),
            "{editor}"
        );
    }
}

#[test]
fn zed_opens_the_folder_of_the_agent_when_only_its_variable_says_so() {
    let plan = JumpPlan::of(&Terminal {
        processes: vec![4821],
        is_zed: true,
        ..terminal(None)
    });

    assert_eq!(
        plan,
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![
                JumpTarget::Folder {
                    bundle_identifier: "dev.zed.Zed".to_owned(),
                    process: 4821,
                    device: "/dev/ttys004".to_owned(),
                },
                application("dev.zed.Zed"),
            ],
        })
    );
}

#[test]
fn any_other_terminal_only_comes_forward() {
    for other in ["dev.warp.Warp-Stable", "org.alacritty", "co.zeit.hyper"] {
        let plan = JumpPlan::of(&Terminal {
            cmux_surface: Some("surface-1".to_owned()),
            processes: vec![4821],
            ..terminal(Some(other))
        });

        assert_eq!(
            plan,
            Some(JumpPlan {
                steps: Vec::new(),
                targets: vec![application(other)],
            }),
            "{other}"
        );
    }
}

#[test]
fn an_agent_application_only_comes_forward_by_its_bundle_or_its_terminal_program() {
    let agent_applications = [
        ("com.t3tools.t3code", "t3code"),
        ("com.stablyai.orca", "Orca"),
    ];

    for (bundle_identifier, program) in agent_applications {
        let only_the_program = Terminal {
            program: Some(program.to_owned()),
            processes: vec![4821],
            ..terminal(None)
        };
        let headless = Terminal {
            device: None,
            processes: vec![4821, 4790],
            ..terminal(Some(bundle_identifier))
        };
        let expected = Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![application(bundle_identifier)],
        });

        assert_eq!(JumpPlan::of(&only_the_program), expected, "{program}");
        assert_eq!(JumpPlan::of(&headless), expected, "{bundle_identifier}");
    }
}

#[test]
fn the_agent_application_of_a_session_is_known_only_by_its_bundle_or_its_terminal_program() {
    let of = |terminal: Terminal| AgentApplication::of(&terminal);

    assert_eq!(
        of(terminal(Some("com.t3tools.t3code"))),
        Some(AgentApplication::T3Code)
    );
    assert_eq!(
        of(terminal(Some("com.stablyai.orca"))),
        Some(AgentApplication::Orca)
    );
    assert_eq!(
        of(Terminal {
            program: Some("Orca".to_owned()),
            ..terminal(None)
        }),
        Some(AgentApplication::Orca)
    );
    assert_eq!(
        of(Terminal {
            program: Some("t3code".to_owned()),
            ..terminal(Some("com.googlecode.iterm2"))
        }),
        None
    );
    for other in [
        Terminal {
            program: Some("orca".to_owned()),
            ..terminal(None)
        },
        terminal(Some("com.stablyai.orca.helper")),
        terminal(Some("com.apple.Terminal")),
        terminal(None),
    ] {
        assert_eq!(of(other.clone()), None, "{other:?}");
    }
}

#[test]
fn the_detail_of_a_session_says_which_agent_application_it_runs_in() {
    let agent_application = |terminal: Terminal| {
        SessionDetail::project(&placed_in(terminal), &SessionIdentifier("first".to_owned()))
            .and_then(|detail| detail.agent_application)
    };

    assert_eq!(
        agent_application(terminal(Some("com.t3tools.t3code"))),
        Some(AgentApplication::T3Code)
    );
    assert_eq!(
        agent_application(terminal(Some("com.stablyai.orca"))),
        Some(AgentApplication::Orca)
    );
    assert_eq!(
        agent_application(terminal(Some("com.apple.Terminal"))),
        None
    );
}

#[test]
fn without_a_known_application_the_first_application_above_the_agent_comes_forward() {
    let unknown = Terminal {
        processes: vec![4821, 4790, 611],
        program: Some("vscode".to_owned()),
        ..terminal(None)
    };
    let in_tmux = Terminal {
        tmux_socket: Some(TMUX_SOCKET.to_owned()),
        tmux_pane: Some("%3".to_owned()),
        ..unknown.clone()
    };
    let in_zellij = Terminal {
        zellij_session: Some("quiet-river".to_owned()),
        zellij_pane: Some("2".to_owned()),
        ..unknown.clone()
    };

    assert_eq!(
        JumpPlan::of(&unknown),
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![JumpTarget::ApplicationOfProcesses {
                processes: vec![4821, 4790, 611],
            }],
        })
    );
    assert_eq!(
        JumpPlan::of(&in_tmux).map(|plan| plan.targets),
        Some(Vec::new())
    );
    assert_eq!(
        JumpPlan::of(&in_zellij).map(|plan| plan.targets),
        Some(Vec::new())
    );
}

#[test]
fn nothing_known_is_no_jump() {
    assert_eq!(JumpPlan::of(&terminal(None)), None);
    assert_eq!(JumpPlan::of(&Terminal::default()), None);
}

#[test]
fn a_value_that_could_not_be_a_pane_or_a_device_is_left_out_of_the_plan() {
    let plan = JumpPlan::of(&Terminal {
        device: Some("/dev/ttyp1".to_owned()),
        iterm_session: Some("w0t1p0:not-an-identifier".to_owned()),
        tmux_socket: Some(TMUX_SOCKET.to_owned()),
        tmux_pane: Some("%3;kill-server".to_owned()),
        zellij_session: Some("-c".to_owned()),
        zellij_pane: Some("2".to_owned()),
        wezterm_pane: Some("$(open)".to_owned()),
        ..terminal(Some("com.googlecode.iterm2"))
    });
    let numbers = JumpPlan::of(&Terminal {
        kitty_socket: Some("/tmp/kitty-81".to_owned()),
        kitty_window: Some("1 --match all".to_owned()),
        tmux_pane: Some("%".to_owned()),
        tmux_socket: Some(TMUX_SOCKET.to_owned()),
        ..terminal(Some("net.kovidgoyal.kitty"))
    });

    assert_eq!(
        plan,
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![application("com.googlecode.iterm2")],
        })
    );
    assert_eq!(
        numbers,
        Some(JumpPlan {
            steps: Vec::new(),
            targets: vec![application("net.kovidgoyal.kitty")],
        })
    );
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
fn a_jump_closes_the_panel_it_was_asked_from_and_only_when_it_goes_somewhere() {
    let in_detail = |terminal: Terminal| NotchState {
        panel: Some(PanelForm::Detail(SessionIdentifier("first".to_owned()))),
        ..placed_in(terminal)
    };

    let jumped = reduce(
        in_detail(terminal(Some("com.apple.Terminal"))),
        jump("first"),
    );
    let nowhere = reduce(in_detail(terminal(None)), jump("first"));

    assert_eq!(jumped.panel, None);
    assert_eq!(
        nowhere.panel,
        Some(PanelForm::Detail(SessionIdentifier("first".to_owned())))
    );
    let from_the_reply = reduce(
        NotchState {
            panel: Some(PanelForm::Reply(SessionIdentifier("first".to_owned()))),
            ..placed_in(terminal(Some("com.apple.Terminal")))
        },
        jump("first"),
    );
    assert_eq!(from_the_reply.panel, None);
}

#[test]
fn a_refused_automation_is_told_once_for_each_application_and_makes_no_sound() {
    let refused = |bundle_identifier: &str| {
        Event::SignalReceived(Signal::AutomationRefused(bundle_identifier.to_owned()))
    };

    let told = [
        refused("com.apple.Terminal"),
        refused("com.apple.Terminal"),
        refused("com.googlecode.iterm2"),
    ]
    .into_iter()
    .fold(NotchState::default(), reduce);

    let kinds: Vec<_> = told.toasts.iter().map(|toast| toast.kind).collect();
    assert_eq!(kinds, [ToastKind::Automation, ToastKind::Automation]);
    assert_eq!(told.cue, None);
}

#[test]
fn the_terminal_of_a_session_is_shown_nowhere_and_never_reaches_a_diagnostic() {
    let placed = placed_in(Terminal {
        tmux_socket: Some(TMUX_SOCKET.to_owned()),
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

fn jump(session: &str) -> Event {
    Event::IntentReceived(Intent::JumpToTerminal(SessionIdentifier(
        session.to_owned(),
    )))
}

fn tab(device: JumpDevice) -> JumpTarget {
    JumpTarget::TerminalTab { device }
}

fn application(bundle_identifier: &str) -> JumpTarget {
    JumpTarget::Application {
        bundle_identifier: bundle_identifier.to_owned(),
    }
}

fn tmux(pane: &str) -> PaneStep {
    PaneStep::Tmux {
        socket: TMUX_SOCKET.to_owned(),
        pane: pane.to_owned(),
    }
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
        changes: None,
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
