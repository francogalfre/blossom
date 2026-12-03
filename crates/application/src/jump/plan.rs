use blossom_domain::session::Terminal;

use super::application::TerminalApplication;

const PSEUDO_TERMINAL_FOLDER: &str = "/dev/ttys";
const LONGEST_PSEUDO_TERMINAL_NUMBER: usize = 6;
const LONGEST_NUMBER: usize = 9;
const PREFIX_OF_A_TMUX_PANE: char = '%';
const SEPARATOR_OF_AN_ITERM_SESSION: char = ':';
const LENGTH_OF_AN_ITERM_IDENTIFIER: usize = 36;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JumpPlan {
    pub steps: Vec<PaneStep>,
    pub targets: Vec<JumpTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaneStep {
    Tmux {
        socket: String,
        pane: String,
    },
    Zellij {
        session: String,
        pane: String,
    },
    Wezterm {
        socket: Option<String>,
        pane: String,
    },
    Kitty {
        socket: String,
        window: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JumpTarget {
    TerminalTab {
        device: JumpDevice,
    },
    ItermSession {
        device: JumpDevice,
        unique_identifier: Option<String>,
    },
    GhosttyTerminal {
        device: JumpDevice,
    },
    Folder {
        bundle_identifier: String,
        process: u32,
        device: String,
    },
    Application {
        bundle_identifier: String,
    },
    ApplicationOfProcesses {
        processes: Vec<u32>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JumpDevice {
    Session(String),
    TmuxClient,
}

impl JumpPlan {
    pub fn of(terminal: &Terminal) -> Option<Self> {
        let application = TerminalApplication::of(terminal);
        let multiplexer = tmux(terminal).or_else(|| zellij(terminal));
        let device = match multiplexer {
            Some(PaneStep::Tmux { .. }) => Some(JumpDevice::TmuxClient),
            Some(_) => None,
            None => pseudo_terminal(terminal).map(JumpDevice::Session),
        };
        let is_in_a_multiplexer = multiplexer.is_some();
        let steps: Vec<PaneStep> = multiplexer
            .into_iter()
            .chain(pane_of(&application, terminal))
            .collect();
        let targets: Vec<JumpTarget> = tab_of(&application, terminal, device)
            .into_iter()
            .chain(folder_of(&application, terminal))
            .chain(application_of(&application, terminal, is_in_a_multiplexer))
            .collect();
        (!steps.is_empty() || !targets.is_empty()).then_some(Self { steps, targets })
    }
}

fn tmux(terminal: &Terminal) -> Option<PaneStep> {
    let pane = terminal.tmux_pane.as_ref().filter(|pane| {
        pane.strip_prefix(PREFIX_OF_A_TMUX_PANE)
            .is_some_and(is_a_number)
    })?;
    Some(PaneStep::Tmux {
        socket: terminal.tmux_socket.clone()?,
        pane: pane.clone(),
    })
}

fn zellij(terminal: &Terminal) -> Option<PaneStep> {
    let session = terminal.zellij_session.as_ref().filter(|session| {
        session
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
    })?;
    Some(PaneStep::Zellij {
        session: session.clone(),
        pane: number(terminal.zellij_pane.as_ref())?,
    })
}

fn pane_of(application: &TerminalApplication, terminal: &Terminal) -> Option<PaneStep> {
    match application {
        TerminalApplication::Wezterm => Some(PaneStep::Wezterm {
            socket: terminal.wezterm_socket.clone(),
            pane: number(terminal.wezterm_pane.as_ref())?,
        }),
        TerminalApplication::Kitty => Some(PaneStep::Kitty {
            socket: terminal.kitty_socket.clone()?,
            window: number(terminal.kitty_window.as_ref())?,
        }),
        _ => None,
    }
}

fn tab_of(
    application: &TerminalApplication,
    terminal: &Terminal,
    device: Option<JumpDevice>,
) -> Option<JumpTarget> {
    let device = device?;
    match application {
        TerminalApplication::Terminal => Some(JumpTarget::TerminalTab { device }),
        TerminalApplication::Iterm => Some(JumpTarget::ItermSession {
            unique_identifier: match device {
                JumpDevice::Session(_) => iterm_identifier(terminal),
                JumpDevice::TmuxClient => None,
            },
            device,
        }),
        TerminalApplication::Ghostty => Some(JumpTarget::GhosttyTerminal { device }),
        _ => None,
    }
}

fn folder_of(application: &TerminalApplication, terminal: &Terminal) -> Option<JumpTarget> {
    let TerminalApplication::Editor { bundle_identifier } = application else {
        return None;
    };
    Some(JumpTarget::Folder {
        bundle_identifier: bundle_identifier.clone(),
        process: *terminal.processes.first()?,
        device: pseudo_terminal(terminal)?,
    })
}

fn application_of(
    application: &TerminalApplication,
    terminal: &Terminal,
    is_in_a_multiplexer: bool,
) -> Option<JumpTarget> {
    match application.bundle_identifier() {
        Some(bundle_identifier) => Some(JumpTarget::Application { bundle_identifier }),
        None if is_in_a_multiplexer || terminal.processes.is_empty() => None,
        None => Some(JumpTarget::ApplicationOfProcesses {
            processes: terminal.processes.clone(),
        }),
    }
}

fn pseudo_terminal(terminal: &Terminal) -> Option<String> {
    terminal.device.clone().filter(|device| {
        device
            .strip_prefix(PSEUDO_TERMINAL_FOLDER)
            .is_some_and(|number| {
                number.len() <= LONGEST_PSEUDO_TERMINAL_NUMBER && is_a_number(number)
            })
    })
}

fn iterm_identifier(terminal: &Terminal) -> Option<String> {
    let (_, identifier) = terminal
        .iterm_session
        .as_ref()?
        .split_once(SEPARATOR_OF_AN_ITERM_SESSION)?;
    let is_an_identifier = identifier.len() == LENGTH_OF_AN_ITERM_IDENTIFIER
        && identifier
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-');
    is_an_identifier.then(|| identifier.to_owned())
}

fn number(value: Option<&String>) -> Option<String> {
    value.filter(|value| is_a_number(value)).cloned()
}

fn is_a_number(value: &str) -> bool {
    (1..=LONGEST_NUMBER).contains(&value.len())
        && value.chars().all(|character| character.is_ascii_digit())
}
