import CoreGraphics

struct EdgeTravel: Equatable {
  private let targets: [CGFloat]

  init(target: CGFloat) {
    targets = [target]
  }

  private init(targets: [CGFloat]) {
    self.targets = targets
  }

  var target: CGFloat {
    targets.last ?? 0
  }

  func heading(to target: CGFloat) -> EdgeTravel {
    guard target != self.target else { return self }
    return EdgeTravel(targets: Array((targets + [target]).suffix(ThemeMotion.rememberedTargets)))
  }

  func limit(_ drawn: CGFloat) -> CGFloat {
    let nearest = (targets.min() ?? drawn) - ThemeMotion.overshootLimit
    let farthest = (targets.max() ?? drawn) + ThemeMotion.overshootLimit
    return min(max(drawn, nearest), farthest)
  }
}
