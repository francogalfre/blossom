use blossom_domain::session::Terminal;
use blossom_protocol::session::SessionTerminal;

pub(super) fn terminal_of(terminal: Box<SessionTerminal>) -> Option<Terminal> {
    let terminal = *terminal;
    Terminal {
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
        is_zed: terminal.zed,
    }
    .kept()
}
