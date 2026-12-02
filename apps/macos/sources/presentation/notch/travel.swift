import CoreGraphics

struct EdgeTravel: Equatable {
  let target: CGFloat
  let origin: CGFloat
  let isOutward: Bool

  init(target: CGFloat) {
    self.target = target
    origin = target
    isOutward = true
  }

  private init(target: CGFloat, origin: CGFloat, isOutward: Bool) {
    self.target = target
    self.origin = origin
    self.isOutward = isOutward
  }

  func heading(to target: CGFloat) -> EdgeTravel {
    EdgeTravel(target: target, origin: self.target, isOutward: target >= self.target)
  }

  func limit(_ drawn: CGFloat) -> CGFloat {
    isOutward
      ? min(drawn, max(target, origin) + ThemeMotion.overshootLimit)
      : max(drawn, min(target, origin))
  }
}
