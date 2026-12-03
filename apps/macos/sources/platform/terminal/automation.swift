public protocol TerminalAutomation: Sendable {
  func run(_ script: TerminalScript, arguments: [String]) -> AutomationOutcome
}

public enum AutomationOutcome: Sendable, Equatable {
  case reached
  case missed
  case refused
}
