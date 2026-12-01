import CoreGraphics

public struct InteractiveRegion: Equatable {
  public let frame: CGRect
  public let canTakeKeys: Bool
  public let takesTheKeyboard: Bool
  public let hasOpenedWithoutAClick: Bool
  public let keepsTheKeysWhereItWas: Bool
  public let subject: String?
}
