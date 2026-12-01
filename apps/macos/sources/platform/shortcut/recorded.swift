public struct RecordedShortcut: Equatable, Sendable {
  public let key: String
  public let holdsCommand: Bool
  public let holdsControl: Bool
  public let holdsOption: Bool
  public let holdsShift: Bool

  public init(
    key: String,
    holdsCommand: Bool,
    holdsControl: Bool,
    holdsOption: Bool,
    holdsShift: Bool
  ) {
    self.key = key
    self.holdsCommand = holdsCommand
    self.holdsControl = holdsControl
    self.holdsOption = holdsOption
    self.holdsShift = holdsShift
  }
}
