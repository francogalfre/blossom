import Foundation

struct TerminalPanes: Sendable {
  private static let wezterm = "com.github.wez.wezterm"
  private static let kitty = "net.kovidgoyal.kitty"
  private static let searchPath = "/usr/bin:/bin:/usr/sbin:/sbin"
  private static let fieldSeparator: Character = "\t"

  let programs: any ProgramRunning
  let finder: ProgramFinder
  let workspace: any TerminalWorkspace
  let home: String
  let temporaryFolder: String

  func focus(_ pane: TerminalPane) -> String? {
    switch pane {
    case .tmux(let socket, let pane):
      return tmux(socket: socket, pane: pane)
    case .zellij(let session, let pane):
      guard TerminalValues.isName(session), TerminalValues.isNumber(pane) else { return nil }
      run("zellij", ["--session=\(session)", "action", "focus-pane-id", "terminal_\(pane)"])
    case .wezterm(let socket, let pane):
      guard TerminalValues.isNumber(pane), socket.map(TerminalValues.isOwnSocket) ?? true else {
        return nil
      }
      run(
        "wezterm", ["cli", "activate-pane", "--pane-id", pane],
        inside: Self.wezterm, adding: socket.map { ["WEZTERM_UNIX_SOCKET": $0] } ?? [:])
    case .kitty(let socket, let window):
      guard TerminalValues.isOwnSocket(socket), TerminalValues.isNumber(window) else { return nil }
      run(
        "kitten", ["@", "--to", "unix:\(socket)", "focus-window", "--match", "id:\(window)"],
        inside: Self.kitty)
    }
    return nil
  }

  private func tmux(socket: String, pane: String) -> String? {
    guard TerminalValues.isOwnSocket(socket), TerminalValues.isTmuxPane(pane) else { return nil }
    let tmux = { (arguments: [String]) in run("tmux", ["-S", socket] + arguments) }
    guard
      let session = tmux(["display-message", "-p", "-t", pane, "#{session_name}"])?.output
        .trimmingCharacters(in: .newlines),
      let clients = tmux(["list-clients", "-F", "#{client_tty}\t#{client_session}"])?.output
    else { return nil }
    let attached: [(device: String, session: String)] =
      clients.split(whereSeparator: \.isNewline).compactMap { line in
        let fields = line.split(separator: Self.fieldSeparator, maxSplits: 1).map(String.init)
        guard fields.count == 2, TerminalValues.isPseudoTerminal(fields[0]) else { return nil }
        return (device: fields[0], session: fields[1])
      }
    guard
      let client = (attached.first { $0.session == session } ?? attached.first)?.device,
      tmux(["switch-client", "-c", client, "-t", pane]) != nil
    else { return nil }
    _ = tmux(["select-window", "-t", pane])
    _ = tmux(["select-pane", "-t", pane])
    return client
  }

  @discardableResult
  private func run(
    _ name: String, _ arguments: [String], inside bundleIdentifier: String? = nil,
    adding environment: [String: String] = [:]
  ) -> ProgramResult? {
    guard
      let program = finder.find(
        name, inside: bundleIdentifier.flatMap { workspace.location(of: $0) })
    else { return nil }
    let base = ["HOME": home, "TMPDIR": temporaryFolder, "PATH": Self.searchPath]
    let result = programs.run(
      program, arguments: arguments,
      environment: base.merging(environment) { _, added in added })
    return result?.hasSucceeded == true ? result : nil
  }
}
