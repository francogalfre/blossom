import Foundation

struct PointerRest {
  private(set) var isResting = false
  private let restDelay: TimeInterval
  private let leaveDelay: TimeInterval
  private var turningInstant: TimeInterval?

  init(restDelay: TimeInterval, leaveDelay: TimeInterval) {
    self.restDelay = restDelay
    self.leaveDelay = leaveDelay
  }

  var pendingInstant: TimeInterval? {
    turningInstant
  }

  mutating func follow(
    isEngaged: Bool,
    isInside: Bool,
    isPressed: Bool,
    at instant: TimeInterval
  ) {
    if isPressed, isInside {
      isResting = true
      turningInstant = nil
      return
    }
    let isTurning = isResting ? !isInside : isEngaged
    guard isTurning else {
      turningInstant = nil
      return
    }
    let turningInstant = self.turningInstant ?? instant + (isResting ? leaveDelay : restDelay)
    if turningInstant <= instant {
      isResting.toggle()
      self.turningInstant = nil
    } else {
      self.turningInstant = turningInstant
    }
  }
}
