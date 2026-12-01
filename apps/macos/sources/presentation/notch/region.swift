import CoreGraphics

public struct InteractiveRegion: Equatable {
  public let frame: CGRect
  public let canTakeKeys: Bool
  public let hasOpenedByItself: Bool
  public let subject: String?
}
