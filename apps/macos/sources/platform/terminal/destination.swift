public enum TerminalDestination: Sendable, Equatable {
  public enum Device: Sendable, Equatable {
    case session(String)
    case tmuxClient
  }

  case terminalTab(Device)
  case itermSession(Device, uniqueIdentifier: String?)
  case ghosttyTerminal(Device)
  case folder(bundleIdentifier: String, process: Int32, device: String)
  case application(bundleIdentifier: String)
  case applicationOfProcesses([Int32])
}
