public struct TerminalJump: Sendable, Equatable {
  let panes: [TerminalPane]
  let destinations: [TerminalDestination]

  public init(panes: [TerminalPane], destinations: [TerminalDestination]) {
    self.panes = panes
    self.destinations = destinations
  }
}
