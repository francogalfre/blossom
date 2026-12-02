import CoreGraphics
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

  @Test func peekClosedUnderThePointerDoesNotOpenAgainUntilThePointerLeavesAndComesBack() {
    let ear = CGRect(x: 360, y: 950, width: 60, height: 32)
    let panel = CGRect(x: 170, y: 754, width: 380, height: 228)
    let onTheEar = CGPoint(x: 390, y: 960)
    let away = CGPoint(x: 900, y: 500)
    var engagement = PointerEngagement(armingDwell: 0.4, answerPause: 0.5)
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    var rested = 0
    var instant = start
    func follow(_ change: (inout PointerEngagement) -> Void) {
      let wasResting = rest.isResting
      change(&engagement)
      rest.follow(
        isEngaged: engagement.isEngaged, isStaying: engagement.isPointerStaying, at: instant)
      if rest.isResting, !wasResting {
        rested += 1
      }
    }
    func show(_ region: CGRect, canTakeKeys: Bool, at location: CGPoint) {
      follow {
        $0.regionChanged(
          to: region,
          canTakeKeys: canTakeKeys,
          hasOpenedWithoutAClick: canTakeKeys,
          showing: nil,
          pointerAt: location,
          at: instant
        )
      }
    }
    func move(to location: CGPoint, after seconds: TimeInterval) {
      instant += seconds
      follow { $0.pointerMoved(to: location, at: instant) }
    }
    func wait(_ seconds: TimeInterval, at location: CGPoint) {
      instant += seconds
      follow { $0.timePassed(until: instant, pointerAt: location) }
    }

    show(ear, canTakeKeys: false, at: away)
    move(to: onTheEar, after: 1)
    wait(restDelay, at: onTheEar)
    #expect(rested == 1)

    show(panel, canTakeKeys: true, at: onTheEar)
    move(to: onTheEar, after: 0.5)
    show(ear, canTakeKeys: false, at: onTheEar)
    for _ in 0..<10 {
      move(to: onTheEar, after: 0.1)
      wait(restDelay, at: onTheEar)
    }
    #expect(rested == 1)

    move(to: away, after: 0.1)
    wait(leaveDelay, at: away)
    #expect(!rest.isResting)

    move(to: onTheEar, after: 0.5)
    wait(restDelay, at: onTheEar)
    #expect(rested == 2)
  }

  private func restingPointer() -> PointerRest {
    var rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
    rest.follow(isEngaged: true, isStaying: true, at: start)
    rest.follow(isEngaged: true, isStaying: true, at: start + restDelay)
    return rest
  }
}
