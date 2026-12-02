import CoreGraphics

struct PointerSwipe {
  enum Phase {
    case began
    case changed
    case ended
  }

  enum Direction {
    case down
    case up
  }

  private enum Axis {
    case vertical
    case horizontal
  }

  private let axisLock: CGFloat
  private let dominance: CGFloat
  private let distance: CGFloat
  private var isTracking = false
  private var hasActed = false
  private var axis: Axis?
  private var acrossTravel: CGFloat = 0
  private var downTravel: CGFloat = 0

  init(axisLock: CGFloat, dominance: CGFloat, distance: CGFloat) {
    self.axisLock = axisLock
    self.dominance = dominance
    self.distance = distance
  }

  mutating func scrolled(
    _ phase: Phase,
    across: CGFloat,
    down: CGFloat,
    isOnTheEar: Bool
  ) -> Direction? {
    switch phase {
    case .began:
      self = PointerSwipe(axisLock: axisLock, dominance: dominance, distance: distance)
      isTracking = isOnTheEar
    case .changed:
      break
    case .ended:
      isTracking = false
      return nil
    }
    guard isTracking, !hasActed else { return nil }
    acrossTravel += across
    downTravel += down
    if axis == nil {
      axis = lockedAxis
    }
    guard axis == .vertical, abs(downTravel) >= distance else { return nil }
    hasActed = true
    return downTravel > 0 ? .down : .up
  }

  private var lockedAxis: Axis? {
    let across = abs(acrossTravel)
    let down = abs(downTravel)
    guard max(across, down) >= axisLock else { return nil }
    if down >= across * dominance {
      return .vertical
    }
    if across >= down * dominance {
      return .horizontal
    }
    return nil
  }
}
