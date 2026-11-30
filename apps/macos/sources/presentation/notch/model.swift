import Bridge
import CoreGraphics
import Observation

@MainActor
@Observable
public final class NotchModel {
  public var ear = Ear(tiles: [], overflowCount: 0, badge: nil)
  let notchSize: CGSize

  public init(notchSize: CGSize) {
    self.notchSize = notchSize
  }
}
