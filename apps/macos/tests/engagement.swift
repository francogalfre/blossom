import CoreGraphics
import Testing

@testable import Platform

struct PointerEngagementTests {
  private let region = CGRect(x: 100, y: 100, width: 380, height: 240)
  private let outside = CGPoint(x: 20, y: 20)
  private let inside = CGPoint(x: 200, y: 200)
  private let alsoInside = CGPoint(x: 201, y: 200)

  @Test func enteringTheRegionArmsTheKeys() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)

    engagement.pointerMoved(to: inside)

    #expect(engagement.hasPointerMovedInside)
    #expect(engagement.isArmed)
  }

  @Test func aRegionThatAppearsUnderARestingPointerNeitherArmsNorTakesTheMouse() {
    var engagement = PointerEngagement()

    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: inside)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
  }

  @Test func movingInsideARegionThatAppearedTakesTheMouseWithoutArming() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: inside)

    engagement.pointerMoved(to: alsoInside)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func aRegionThatGrowsUnderARestingPointerIgnoresTheMouseUntilItMoves() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: inside)
    engagement.pointerMoved(to: alsoInside)

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      pointerAt: alsoInside
    )

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)

    engagement.pointerMoved(to: inside)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func aRegionThatGrowsUnderAnEngagedPointerKeepsTheMouseAndTheKeys() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)
    engagement.pointerMoved(to: inside)

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      pointerAt: inside
    )

    #expect(engagement.hasPointerMovedInside)
    #expect(engagement.isArmed)
  }

  @Test func pressingInsideArmsAfterThePointerMovedInside() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: inside)
    engagement.pointerMoved(to: alsoInside)

    engagement.pointerPressed(at: alsoInside)

    #expect(engagement.isArmed)
  }

  @Test func pressingOutsideTheRegionDoesNotArm() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)

    engagement.pointerPressed(at: outside)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func leavingTheRegionDisarmsAndGivesTheMouseBack() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)
    engagement.pointerMoved(to: inside)

    engagement.pointerMoved(to: outside)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func aDragThatLeavesTheRegionDisarmsLikeAnyMovement() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)
    engagement.pointerMoved(to: inside)
    engagement.pointerPressed(at: inside)

    engagement.pointerMoved(to: outside)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func thePointerPushedAgainstTheTopEdgeIsInside() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)

    engagement.pointerMoved(to: CGPoint(x: 200, y: region.maxY))

    #expect(engagement.hasPointerMovedInside)
    #expect(engagement.isArmed)
  }

  @Test func aRegionThatMovesAwayFromThePointerDisarms() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)
    engagement.pointerMoved(to: inside)

    engagement.regionChanged(
      to: region.offsetBy(dx: 1000, dy: 0),
      canTakeKeys: true,
      pointerAt: inside
    )

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func enteringARegionThatTakesNoKeysEngagesWithoutArming() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: false, pointerAt: outside)

    engagement.pointerMoved(to: inside)

    #expect(engagement.isEngaged)
    #expect(!engagement.isArmed)

    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: inside)

    #expect(engagement.isArmed)
  }

  @Test func aRegionThatStopsTakingKeysDisarmsUntilTheNextInteraction() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)
    engagement.pointerMoved(to: inside)

    engagement.regionChanged(to: region, canTakeKeys: false, pointerAt: inside)
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: inside)
    engagement.pointerMoved(to: alsoInside)

    #expect(!engagement.isArmed)

    engagement.pointerPressed(at: alsoInside)

    #expect(engagement.isArmed)
  }

  @Test func losingTheKeyboardDisarmsUntilTheNextInteraction() {
    var engagement = PointerEngagement()
    engagement.regionChanged(to: region, canTakeKeys: true, pointerAt: outside)
    engagement.pointerMoved(to: inside)

    engagement.keyboardLost()
    engagement.pointerMoved(to: alsoInside)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)

    engagement.pointerPressed(at: alsoInside)

    #expect(engagement.isArmed)
  }
}
