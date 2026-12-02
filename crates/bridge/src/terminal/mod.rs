mod jumper;

use std::sync::Arc;

use blossom_application::ports::Terminals;
use blossom_domain::session::Terminal;
pub use jumper::TerminalJumper;

#[derive(uniffi::Record)]
pub struct SessionTerminal {
    pub device: Option<String>,
    pub processes: Vec<u32>,
    pub program: Option<String>,
    pub bundle_identifier: Option<String>,
    pub iterm_session: Option<String>,
    pub tmux_socket: Option<String>,
    pub tmux_pane: Option<String>,
    pub wezterm_socket: Option<String>,
    pub wezterm_pane: Option<String>,
    pub kitty_socket: Option<String>,
    pub kitty_window: Option<String>,
    pub zellij_session: Option<String>,
    pub zellij_pane: Option<String>,
    pub cmux_surface: Option<String>,
    pub is_zed: bool,
}

pub struct ForeignTerminals(pub Arc<dyn TerminalJumper>);

impl Terminals for ForeignTerminals {
    fn jump(&self, terminal: &Terminal) {
        self.0.jump(SessionTerminal::from(terminal.clone()));
    }
}

impl From<Terminal> for SessionTerminal {
    fn from(terminal: Terminal) -> Self {
        Self {
            device: terminal.device,
            processes: terminal.processes,
            program: terminal.program,
            bundle_identifier: terminal.bundle_identifier,
            iterm_session: terminal.iterm_session,
            tmux_socket: terminal.tmux_socket,
            tmux_pane: terminal.tmux_pane,
            wezterm_socket: terminal.wezterm_socket,
            wezterm_pane: terminal.wezterm_pane,
            kitty_socket: terminal.kitty_socket,
            kitty_window: terminal.kitty_window,
            zellij_session: terminal.zellij_session,
            zellij_pane: terminal.zellij_pane,
            cmux_surface: terminal.cmux_surface,
            is_zed: terminal.is_zed,
        }
    }
}
