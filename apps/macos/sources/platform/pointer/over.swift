import CoreGraphics

struct PointerOver {
  private(set) var isOver = false
  private var region: CGRect?

  mutating func regionChanged(to region: CGRect?, pointerAt location: CGPoint) {
    self.region = region
    isOver = isOver && PointerEngagement.isInside(region, location)
  }

  mutating func pointerMoved(to location: CGPoint) {
    isOver = PointerEngagement.isInside(region, location)
  }
}
