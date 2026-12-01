public struct RecordedShortcut: Equatable, Sendable {
  public let key: String
  public let holdsCommand: Bool
  public let holdsControl: Bool
  public let holdsOption: Bool
  public let holdsShift: Bool
}
