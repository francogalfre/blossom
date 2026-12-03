public enum TerminalPane: Sendable, Equatable {
  case tmux(socket: String, pane: String)
  case zellij(session: String, pane: String)
  case wezterm(socket: String?, pane: String)
  case kitty(socket: String, window: String)
}
