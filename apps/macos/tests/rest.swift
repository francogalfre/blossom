import Foundation
import Testing

@testable import Platform

struct PointerRestTests {
  private let restDelay: TimeInterval = 0.15
  private let leaveDelay: TimeInterval = 0.3
  private let start: TimeInterval = 100

  @Test func aPointerThatStaysEngagedForTheDelayRests() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)

    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == start + restDelay)

    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start + restDelay / 2)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == start + restDelay)

    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start + restDelay)

    #expect(rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func aPointerThatCrossesOnItsWayElsewhereDoesNotRest() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start)

    rest.follow(isEngaged: false, isInside: false, isPressed: false, at: start + restDelay / 2)
    rest.follow(isEngaged: false, isInside: false, isPressed: false, at: start + restDelay)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func enteringAgainStartsTheDelayAgain() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start)
    rest.follow(isEngaged: false, isInside: false, isPressed: false, at: start + restDelay / 2)

    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start + restDelay)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == start + restDelay + restDelay)
  }

  @Test func aPointerThatIsInsideWithoutHavingEnteredDoesNotRest() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)

    rest.follow(isEngaged: false, isInside: true, isPressed: false, at: start)
    rest.follow(isEngaged: false, isInside: true, isPressed: false, at: start + restDelay)

    #expect(!rest.isResting)
  }

  @Test func aRestingPointerLeavesOnceItHasStayedOutsideForTheDelay() {
    var rest = restingPointer()
    let leaving = start + 10

    rest.follow(isEngaged: false, isInside: false, isPressed: false, at: leaving)

    #expect(rest.isResting)
    #expect(rest.pendingInstant == leaving + leaveDelay)

    rest.follow(isEngaged: false, isInside: false, isPressed: false, at: leaving + leaveDelay)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func comingBackBeforeTheDelayKeepsThePointerResting() {
    var rest = restingPointer()
    let leaving = start + 10
    rest.follow(isEngaged: false, isInside: false, isPressed: false, at: leaving)

    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: leaving + leaveDelay / 2)
    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: leaving + leaveDelay)

    #expect(rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func aRestingPointerThatIsNoLongerEngagedStaysWhileItIsInside() {
    var rest = restingPointer()

    rest.follow(isEngaged: false, isInside: true, isPressed: false, at: start + 10)
    rest.follow(isEngaged: false, isInside: true, isPressed: false, at: start + 20)

    #expect(rest.isResting)
  }

  @Test func aPressInsideRestsAtOnceAndOneOutsideDoesNot() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)

    rest.follow(isEngaged: false, isInside: false, isPressed: true, at: start)

    #expect(!rest.isResting)

    rest.follow(isEngaged: true, isInside: true, isPressed: true, at: start)

    #expect(rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  private func restingPointer() -> PointerRest {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start)
    rest.follow(isEngaged: true, isInside: true, isPressed: false, at: start + restDelay)
    return rest
  }
}
