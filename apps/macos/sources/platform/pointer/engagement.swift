import CoreGraphics
import Foundation

struct PointerEngagement {
  private(set) var hasPointerMovedInside = false
  private(set) var isEngaged = false
  private(set) var isArmed = false
  private(set) var isPointerInside = false
  private(set) var isPointerStaying = false
  private let armingDwell: TimeInterval
  private let answerPause: TimeInterval
  private var region: CGRect?
  private var regionThePointerStaysIn: CGRect?
  private var canTakeKeys = false
  private var hasOpenedWithoutAClick = false
  private var keepsTheKeysWhereItWas = false
  private var subject: String?
  private var armingInstant: TimeInterval?
  private var answeringInstant = -TimeInterval.infinity

  init(armingDwell: TimeInterval, answerPause: TimeInterval) {
    self.armingDwell = armingDwell
    self.answerPause = answerPause
  }

  var pendingArmingInstant: TimeInterval? {
    isArmed ? nil : armingInstant
  }

  var isKeepingTheKeysWhereThePanelWas: Bool {
    isEngaged && isStayingWhereAPanelThatKeepsTheKeysWas
  }

  func isArmed(for subject: String) -> Bool {
    isArmed && subject == self.subject && !isKeepingTheKeysWhereThePanelWas
  }

  func canAnswer(_ subject: String, at instant: TimeInterval) -> Bool {
    isArmed(for: subject) && hasPaused(for: subject, at: instant)
  }

  func isShowing(_ subject: String) -> Bool {
    subject == self.subject
  }

  func isOnTheTopEdge(_ location: CGPoint) -> Bool {
    isNearTheTop(location, within: Self.topEdgeThickness)
  }

  func isNearTheTop(_ location: CGPoint, within depth: CGFloat) -> Bool {
    guard let region, Self.isInside(region, location) else { return false }
    return location.y >= region.maxY - depth
  }

  func hasPaused(for subject: String, at instant: TimeInterval) -> Bool {
    isShowing(subject) && answeringInstant <= instant
  }

  mutating func regionChanged(
    to region: CGRect?,
    canTakeKeys: Bool,
    hasOpenedWithoutAClick: Bool,
    keepsTheKeysWhereItWas: Bool = false,
    showing subject: String?,
    pointerAt location: CGPoint,
    at instant: TimeInterval
  ) {
    let hasStoppedTakingKeys = self.canTakeKeys && !canTakeKeys
    let wasUnasked = self.canTakeKeys && self.hasOpenedWithoutAClick
    let isUnasked = canTakeKeys && hasOpenedWithoutAClick
    let hasGainedASubject = subject != nil && subject != self.subject
    let hasBecomeUnasked = isUnasked && (!wasUnasked || hasGainedASubject)
    let keepsTheMouse = hasPointerMovedInside && !(hasBecomeUnasked && subject != nil)
    let previousRegion = self.region
    let wasInside = Self.isInside(previousRegion, location)
    if subject != self.subject {
      answeringInstant = instant + answerPause
    }
    self.region = region
    self.canTakeKeys = canTakeKeys
    self.hasOpenedWithoutAClick = hasOpenedWithoutAClick
    self.keepsTheKeysWhereItWas = keepsTheKeysWhereItWas
    self.subject = subject
    isPointerInside = Self.isInside(region, location)
    if !canTakeKeys {
      regionThePointerStaysIn = nil
    } else if wasInside, !isPointerInside {
      regionThePointerStaysIn = previousRegion
    }
    updateStaying(at: location)
    let keepsTheKeys = isArmed && isStayingWhereAPanelThatKeepsTheKeysWas
    isEngaged =
      isEngaged && (isPointerInside || keepsTheKeys) && !hasStoppedTakingKeys && !hasBecomeUnasked
    hasPointerMovedInside = isPointerInside && (isEngaged || keepsTheMouse)
    updateArming(at: instant, after: armingDwell)
  }

  mutating func pointerMoved(to location: CGPoint, at instant: TimeInterval) {
    let wasInside = isPointerInside
    isPointerInside = Self.isInside(region, location)
    updateStaying(at: location)
    hasPointerMovedInside = isPointerInside
    isEngaged =
      isPointerInside
      ? isEngaged || !wasInside : isEngaged && isStayingWhereAPanelThatKeepsTheKeysWas
    updateArming(at: instant, after: armingDwell)
  }

  mutating func pointerPressed(on location: CGPoint, at instant: TimeInterval) {
    isPointerInside = Self.isInside(region, location)
    updateStaying(at: location)
    hasPointerMovedInside = isPointerInside
    isEngaged = isPointerInside
    updateArming(at: instant, after: 0)
  }

  mutating func timePassed(until instant: TimeInterval, pointerAt location: CGPoint) {
    isPointerInside = Self.isInside(region, location)
    updateStaying(at: location)
    hasPointerMovedInside = hasPointerMovedInside && isPointerInside
    isEngaged = isEngaged && (isPointerInside || isStayingWhereAPanelThatKeepsTheKeysWas)
    updateArming(at: instant, after: armingDwell)
  }

  mutating func keyboardLost() {
    isEngaged = false
    disarm()
  }

  private var isStayingWhereAPanelThatKeepsTheKeysWas: Bool {
    keepsTheKeysWhereItWas && !isPointerInside && regionThePointerStaysIn != nil
  }

  private mutating func updateStaying(at location: CGPoint) {
    if isPointerInside || !Self.isInside(regionThePointerStaysIn, location) {
      regionThePointerStaysIn = nil
    }
    isPointerStaying = isPointerInside || regionThePointerStaysIn != nil
  }

  private mutating func updateArming(at instant: TimeInterval, after dwell: TimeInterval) {
    guard isEngaged, canTakeKeys else {
      disarm()
      return
    }
    let armingInstant = min(self.armingInstant ?? .infinity, instant + dwell)
    self.armingInstant = armingInstant
    isArmed = armingInstant <= instant
  }

  private mutating func disarm() {
    armingInstant = nil
    isArmed = false
  }

  private static let topEdgeThickness: CGFloat = 1

  private static func isInside(_ region: CGRect?, _ location: CGPoint) -> Bool {
    guard let region else { return false }
    let isInsideHorizontally = region.minX <= location.x && location.x < region.maxX
    let isInsideUpToTheTopEdge = region.minY <= location.y && location.y <= region.maxY
    return isInsideHorizontally && isInsideUpToTheTopEdge
  }
}
