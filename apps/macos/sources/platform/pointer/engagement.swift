import CoreGraphics

struct PointerEngagement {
  private(set) var hasPointerMovedInside = false
  private(set) var isEngaged = false
  private var isPointerInside = false
  private var region: CGRect?
  private var canTakeKeys = false

  var isArmed: Bool { isEngaged && canTakeKeys }

  mutating func regionChanged(
    to region: CGRect?,
    canTakeKeys: Bool,
    pointerAt location: CGPoint
  ) {
    let hasStoppedTakingKeys = self.canTakeKeys && !canTakeKeys
    self.region = region
    self.canTakeKeys = canTakeKeys
    isPointerInside = isInsideTheRegion(location)
    isEngaged = isEngaged && isPointerInside && !hasStoppedTakingKeys
    hasPointerMovedInside = isEngaged
  }

  mutating func pointerMoved(to location: CGPoint) {
    let wasInside = isPointerInside
    isPointerInside = isInsideTheRegion(location)
    hasPointerMovedInside = isPointerInside
    isEngaged = isPointerInside && (isEngaged || !wasInside)
  }

  mutating func pointerPressed(at location: CGPoint) {
    isPointerInside = isInsideTheRegion(location)
    hasPointerMovedInside = isPointerInside
    isEngaged = isPointerInside
  }

  mutating func keyboardLost() {
    isEngaged = false
  }

  private func isInsideTheRegion(_ location: CGPoint) -> Bool {
    guard let region else { return false }
    let isInsideHorizontally = region.minX <= location.x && location.x < region.maxX
    let isInsideUpToTheTopEdge = region.minY <= location.y && location.y <= region.maxY
    return isInsideHorizontally && isInsideUpToTheTopEdge
  }
}
