import CoreGraphics
import Testing

@testable import Platform

struct PointerSwipeTests {
  private func swipe() -> PointerSwipe {
    PointerSwipe(axisLock: 4, dominance: 1.5, distance: 16)
  }

  @Test func twoFingersDownOnTheEarSwipeDownOnceTheyTravelTheDistance() {
    var swipe = swipe()

    #expect(swipe.scrolled(.began, across: 0, down: 2, isOnTheEar: true) == nil)
    #expect(swipe.scrolled(.changed, across: 0, down: 8, isOnTheEar: true) == nil)
    #expect(swipe.scrolled(.changed, across: 1, down: 6, isOnTheEar: true) == .down)
  }

  @Test func twoFingersUpSwipeUp() {
    var swipe = swipe()

    _ = swipe.scrolled(.began, across: 0, down: -10, isOnTheEar: true)

    #expect(swipe.scrolled(.changed, across: 0, down: -10, isOnTheEar: true) == .up)
  }

  @Test func aGestureActsOnceHoweverFarItGoes() {
    var swipe = swipe()
    _ = swipe.scrolled(.began, across: 0, down: 0, isOnTheEar: true)
    _ = swipe.scrolled(.changed, across: 0, down: 20, isOnTheEar: true)

    #expect(swipe.scrolled(.changed, across: 0, down: 40, isOnTheEar: true) == nil)
    #expect(swipe.scrolled(.changed, across: 0, down: -80, isOnTheEar: true) == nil)
  }

  @Test func theNextGestureActsAgain() {
    var swipe = swipe()
    _ = swipe.scrolled(.began, across: 0, down: 20, isOnTheEar: true)
    _ = swipe.scrolled(.ended, across: 0, down: 0, isOnTheEar: true)

    _ = swipe.scrolled(.began, across: 0, down: 0, isOnTheEar: true)

    #expect(swipe.scrolled(.changed, across: 0, down: -20, isOnTheEar: true) == .up)
  }

  @Test func aGestureThatLocksAcrossNeverActs() {
    var swipe = swipe()
    _ = swipe.scrolled(.began, across: 6, down: 1, isOnTheEar: true)

    #expect(swipe.scrolled(.changed, across: 0, down: 30, isOnTheEar: true) == nil)
  }

  @Test func theAxisWaitsUntilOneDirectionDominates() {
    var swipe = swipe()
    _ = swipe.scrolled(.began, across: 4, down: 4, isOnTheEar: true)

    #expect(swipe.scrolled(.changed, across: 0, down: 12, isOnTheEar: true) == .down)
  }

  @Test func aGestureThatBeginsOffTheEarNeverActs() {
    var swipe = swipe()
    _ = swipe.scrolled(.began, across: 0, down: 0, isOnTheEar: false)

    #expect(swipe.scrolled(.changed, across: 0, down: 30, isOnTheEar: true) == nil)
  }

  @Test func scrollingWithoutABeginningActsOnNothing() {
    var swipe = swipe()

    #expect(swipe.scrolled(.changed, across: 0, down: 30, isOnTheEar: true) == nil)
  }
}
