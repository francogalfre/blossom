import Foundation
import Testing

@testable import Platform

struct PointerRestTests {
  private let restDelay: TimeInterval = 0.15
  private let leaveDelay: TimeInterval = 0.3
  private let start: TimeInterval = 100

  @Test func aPointerThatStaysEngagedForTheDelayRests() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)

    rest.follow(isEngaged: true, isStaying: true, at: start)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == start + restDelay)

    rest.follow(isEngaged: true, isStaying: true, at: start + restDelay / 2)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == start + restDelay)

    rest.follow(isEngaged: true, isStaying: true, at: start + restDelay)

    #expect(rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func aPointerThatCrossesOnItsWayElsewhereDoesNotRest() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isStaying: true, at: start)

    rest.follow(isEngaged: false, isStaying: false, at: start + restDelay / 2)
    rest.follow(isEngaged: false, isStaying: false, at: start + restDelay)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func enteringAgainStartsTheDelayAgain() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isStaying: true, at: start)
    rest.follow(isEngaged: false, isStaying: false, at: start + restDelay / 2)

    rest.follow(isEngaged: true, isStaying: true, at: start + restDelay)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == start + restDelay + restDelay)
  }

  @Test func aPointerThatIsInsideWithoutHavingEnteredDoesNotRest() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)

    rest.follow(isEngaged: false, isStaying: true, at: start)
    rest.follow(isEngaged: false, isStaying: true, at: start + restDelay)

    #expect(!rest.isResting)
  }

  @Test func aRestingPointerLeavesOnceItHasStayedOutsideForTheDelay() {
    var rest = restingPointer()
    let leaving = start + 10

    rest.follow(isEngaged: false, isStaying: false, at: leaving)

    #expect(rest.isResting)
    #expect(rest.pendingInstant == leaving + leaveDelay)

    rest.follow(isEngaged: false, isStaying: false, at: leaving + leaveDelay)

    #expect(!rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func comingBackBeforeTheDelayKeepsThePointerResting() {
    var rest = restingPointer()
    let leaving = start + 10
    rest.follow(isEngaged: false, isStaying: false, at: leaving)

    rest.follow(isEngaged: true, isStaying: true, at: leaving + leaveDelay / 2)
    rest.follow(isEngaged: true, isStaying: true, at: leaving + leaveDelay)

    #expect(rest.isResting)
    #expect(rest.pendingInstant == nil)
  }

  @Test func aRestingPointerThatIsNoLongerEngagedStaysWhileItIsInside() {
    var rest = restingPointer()

    rest.follow(isEngaged: false, isStaying: true, at: start + 10)
    rest.follow(isEngaged: false, isStaying: true, at: start + 20)

    #expect(rest.isResting)
  }

  @Test func aPointerToldToRestAtOnceRestsWithoutTheDelay() {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isStaying: true, at: start)

    rest.restAtOnce()

    #expect(rest.isResting)
    #expect(rest.pendingInstant == nil)

    rest.follow(isEngaged: false, isStaying: false, at: start)
    rest.follow(isEngaged: false, isStaying: false, at: start + leaveDelay)

    #expect(!rest.isResting)
  }

  private func restingPointer() -> PointerRest {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isStaying: true, at: start)
    rest.follow(isEngaged: true, isStaying: true, at: start + restDelay)
    return rest
  }
}
