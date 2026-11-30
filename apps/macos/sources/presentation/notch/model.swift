import Bridge
import CoreGraphics
import Observation

@MainActor
@Observable
public final class NotchModel {
  public var ear = Ear(tiles: [], overflowCount: 0, badge: nil)
  public var notchSize = CGSize.zero

  public init() {}
}
