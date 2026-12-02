import CoreGraphics

public struct MenuBarHeights {
  struct Screen: Hashable {
    let displayIdentifier: UInt32
    let width: CGFloat
    let height: CGFloat
    let scale: CGFloat

    func hash(into hasher: inout Hasher) {
      hasher.combine(displayIdentifier)
      hasher.combine(width)
      hasher.combine(height)
      hasher.combine(scale)
    }
  }

  private var measured: [Screen: CGFloat] = [:]

  public init() {}

  mutating func height(
    shown: CGFloat,
    statusBarThickness: CGFloat,
    on screen: Screen
  ) -> CGFloat {
    guard shown > 0 else { return measured[screen] ?? statusBarThickness }
    let height = NotchGeometry.menuBarHeight(shown: shown, statusBarThickness: statusBarThickness)
    measured[screen] = height
    return height
  }
}
