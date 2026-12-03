use blossom_application::jump;

#[derive(uniffi::Record)]
pub struct JumpPlan {
    pub steps: Vec<PaneStep>,
    pub targets: Vec<JumpTarget>,
}

#[derive(uniffi::Enum)]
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

#[derive(uniffi::Enum)]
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

#[derive(uniffi::Enum)]
pub enum JumpDevice {
    Session { device: String },
    TmuxClient,
}

impl From<jump::JumpPlan> for JumpPlan {
    fn from(plan: jump::JumpPlan) -> Self {
        Self {
            steps: plan.steps.into_iter().map(PaneStep::from).collect(),
            targets: plan.targets.into_iter().map(JumpTarget::from).collect(),
        }
    }
}

impl From<jump::PaneStep> for PaneStep {
    fn from(step: jump::PaneStep) -> Self {
        match step {
            jump::PaneStep::Tmux { socket, pane } => Self::Tmux { socket, pane },
            jump::PaneStep::Zellij { session, pane } => Self::Zellij { session, pane },
            jump::PaneStep::Wezterm { socket, pane } => Self::Wezterm { socket, pane },
            jump::PaneStep::Kitty { socket, window } => Self::Kitty { socket, window },
        }
    }
}

impl From<jump::JumpTarget> for JumpTarget {
    fn from(target: jump::JumpTarget) -> Self {
        match target {
            jump::JumpTarget::TerminalTab { device } => Self::TerminalTab {
                device: device.into(),
            },
            jump::JumpTarget::ItermSession {
                device,
                unique_identifier,
            } => Self::ItermSession {
                device: device.into(),
                unique_identifier,
            },
            jump::JumpTarget::GhosttyTerminal { device } => Self::GhosttyTerminal {
                device: device.into(),
            },
            jump::JumpTarget::Folder {
                bundle_identifier,
                process,
                device,
            } => Self::Folder {
                bundle_identifier,
                process,
                device,
            },
            jump::JumpTarget::Application { bundle_identifier } => {
                Self::Application { bundle_identifier }
            }
            jump::JumpTarget::ApplicationOfProcesses { processes } => {
                Self::ApplicationOfProcesses { processes }
            }
        }
    }
}

impl From<jump::JumpDevice> for JumpDevice {
    fn from(device: jump::JumpDevice) -> Self {
        match device {
            jump::JumpDevice::Session(device) => Self::Session { device },
            jump::JumpDevice::TmuxClient => Self::TmuxClient,
        }
    }
}
