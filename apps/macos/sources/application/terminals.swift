import Bridge
import Platform

final class TerminalJumps: TerminalJumper {
  func jump(terminal: SessionTerminal) {
    guard let bundleIdentifier = terminal.bundleIdentifier else { return }
    Task { @MainActor in
      TerminalOpener.bringForward(bundleIdentifier: bundleIdentifier)
    }
  }
}
