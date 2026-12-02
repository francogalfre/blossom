import CoreGraphics
import Foundation
import Testing

@testable import Platform

struct PointerEngagementTests {
  private let region = CGRect(x: 100, y: 100, width: 380, height: 240)
  private let outside = CGPoint(x: 20, y: 20)
  private let inside = CGPoint(x: 200, y: 200)
  private let alsoInside = CGPoint(x: 201, y: 200)
  private let armingDwell: TimeInterval = 0.4
  private let answerPause: TimeInterval = 0.5
  private let start: TimeInterval = 100

  private var beforeTheDwell: TimeInterval { start + armingDwell / 2 }
  private var afterTheDwell: TimeInterval { start + armingDwell }

  @Test func enteringTheRegionTakesTheMouseWithoutArmingTheKeys() {
    var engagement = engagementOutsideTheRegion()

    engagement.pointerMoved(to: inside, at: start)

    #expect(engagement.hasPointerMovedInside)
    #expect(engagement.isEngaged)
    #expect(!engagement.isArmed)
    #expect(engagement.pendingArmingInstant == afterTheDwell)
  }

  @Test func stayingInsideForTheDwellArmsTheKeys() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.timePassed(until: beforeTheDwell, pointerAt: inside)

    #expect(!engagement.isArmed)

    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(engagement.isArmed)
    #expect(engagement.pendingArmingInstant == nil)
  }

  @Test func movingInsideDuringTheDwellNeitherArmsNorRestartsIt() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.pointerMoved(to: alsoInside, at: beforeTheDwell)

    #expect(!engagement.isArmed)
    #expect(engagement.pendingArmingInstant == afterTheDwell)

    engagement.pointerMoved(to: inside, at: afterTheDwell)

    #expect(engagement.isArmed)
  }

  @Test func crossingTheRegionArmsNothing() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.pointerMoved(to: outside, at: beforeTheDwell)
    engagement.timePassed(until: afterTheDwell, pointerAt: outside)

    #expect(!engagement.isArmed)
    #expect(engagement.pendingArmingInstant == nil)
  }

  @Test func theDwellArmsNothingWhenItFindsThePointerOutside() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.timePassed(until: afterTheDwell, pointerAt: outside)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
    #expect(engagement.pendingArmingInstant == nil)
  }

  @Test func enteringAgainStartsTheDwellAgain() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)
    engagement.pointerMoved(to: outside, at: beforeTheDwell)

    engagement.pointerMoved(to: inside, at: beforeTheDwell)
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(!engagement.isArmed)

    engagement.timePassed(until: beforeTheDwell + armingDwell, pointerAt: inside)

    #expect(engagement.isArmed)
  }

  @Test func pressingInsideArmsAtOnce() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.pointerPressed(on: inside, at: start)

    #expect(engagement.isArmed)
    #expect(engagement.pendingArmingInstant == nil)
  }

  @Test func aPanelThatOpenedByItselfIsChosenWithVoiceOverOnlyAfterThePauseAndNeverArms() {
    let engagement = engagementOutsideTheRegion(hasOpenedWithoutAClick: true)

    #expect(!engagement.hasPaused(for: "first", at: start + answerPause / 2))
    #expect(engagement.hasPaused(for: "first", at: start + answerPause))
    #expect(!engagement.hasPaused(for: "second", at: start + answerPause))
    #expect(!engagement.canAnswer("first", at: start + answerPause))
  }

  @Test func aRegionThatAppearsUnderARestingPointerNeitherArmsNorTakesTheMouse() {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: start
    )
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
  }

  @Test func movingInsideARegionThatAppearedTakesTheMouseWithoutEverArming() {
    var engagement = engagementRestingInsideTheRegion()

    engagement.pointerMoved(to: alsoInside, at: start)
    engagement.timePassed(until: afterTheDwell, pointerAt: alsoInside)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
    #expect(engagement.pendingArmingInstant == nil)
  }

  @Test func aRegionThatGrowsUnderARestingPointerIgnoresTheMouseUntilItMoves() {
    var engagement = engagementRestingInsideTheRegion()
    let justAbove = CGPoint(x: 200, y: 360)
    engagement.pointerMoved(to: alsoInside, at: start)
    engagement.pointerMoved(to: justAbove, at: start)

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: justAbove,
      at: start
    )

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)

    engagement.pointerMoved(to: inside, at: afterTheDwell)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func aRegionThatGrowsAroundAPointerThatHadTheMouseLeavesItTheMouse() {
    var engagement = engagementRestingInsideTheRegion()
    engagement.pointerMoved(to: alsoInside, at: start)

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: alsoInside,
      at: start
    )

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
  }

  @Test func aRegionThatGrowsUnderAnArmedPointerKeepsTheMouseAndTheKeys() {
    var engagement = armedEngagement()

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(engagement.hasPointerMovedInside)
    #expect(engagement.isArmed)
  }

  @Test func pressingInsideArmsAfterThePointerMovedInside() {
    var engagement = engagementRestingInsideTheRegion()
    engagement.pointerMoved(to: alsoInside, at: start)

    engagement.pointerPressed(on: alsoInside, at: start)

    #expect(engagement.isArmed)
  }

  @Test func pressingOutsideTheRegionDoesNotArm() {
    var engagement = engagementOutsideTheRegion()

    engagement.pointerPressed(on: outside, at: start)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func leavingTheRegionDisarmsAndGivesTheMouseBack() {
    var engagement = armedEngagement()

    engagement.pointerMoved(to: outside, at: afterTheDwell)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func aDragThatLeavesTheRegionDisarmsLikeAnyMovement() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)
    engagement.pointerPressed(on: inside, at: start)

    engagement.pointerMoved(to: outside, at: start)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
  }

  @Test func thePointerPushedAgainstTheTopEdgeIsInside() {
    var engagement = engagementOutsideTheRegion()

    let topEdge = CGPoint(x: 200, y: region.maxY)

    engagement.pointerMoved(to: topEdge, at: start)
    engagement.timePassed(until: afterTheDwell, pointerAt: topEdge)

    #expect(engagement.hasPointerMovedInside)
    #expect(engagement.isArmed)
  }

  @Test func aPanelNobodyAskedForThatMovesAwayFromThePointerDisarms() {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "first",
      pointerAt: outside,
      at: start
    )
    engagement.pointerMoved(to: inside, at: start)
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)
    #expect(engagement.isArmed)

    engagement.regionChanged(
      to: region.offsetBy(dx: 1000, dy: 0),
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "second",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(engagement.isPointerStaying)
    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
  }

  @Test func theDwellStartsWhenTheRegionStartsTakingKeys() {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    engagement.regionChanged(
      to: region,
      canTakeKeys: false,
      hasOpenedWithoutAClick: false,
      showing: nil,
      pointerAt: outside,
      at: start
    )

    engagement.pointerMoved(to: inside, at: start)
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(engagement.isEngaged)
    #expect(!engagement.isArmed)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(!engagement.isArmed)

    engagement.timePassed(until: afterTheDwell + armingDwell, pointerAt: inside)

    #expect(engagement.isArmed)
  }

  @Test func aRegionThatStopsTakingKeysDisarmsUntilTheNextInteraction() {
    var engagement = armedEngagement()

    engagement.regionChanged(
      to: region,
      canTakeKeys: false,
      hasOpenedWithoutAClick: false,
      showing: nil,
      pointerAt: inside,
      at: afterTheDwell
    )
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: afterTheDwell
    )
    engagement.pointerMoved(to: alsoInside, at: afterTheDwell)
    engagement.timePassed(until: afterTheDwell + armingDwell, pointerAt: alsoInside)

    #expect(!engagement.isArmed)

    engagement.pointerPressed(on: alsoInside, at: afterTheDwell + armingDwell)

    #expect(engagement.isArmed)
  }

  @Test func losingTheKeyboardDisarmsUntilTheNextInteraction() {
    var engagement = armedEngagement()

    engagement.keyboardLost()
    engagement.pointerMoved(to: alsoInside, at: afterTheDwell)
    engagement.timePassed(until: afterTheDwell + armingDwell, pointerAt: alsoInside)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)
    #expect(engagement.pendingArmingInstant == nil)

    engagement.pointerPressed(on: alsoInside, at: afterTheDwell + armingDwell)

    #expect(engagement.isArmed)
  }

  @Test func enteringAgainAfterLosingTheKeyboardArmsAfterADwell() {
    var engagement = armedEngagement()
    engagement.keyboardLost()

    engagement.pointerMoved(to: outside, at: afterTheDwell)
    engagement.pointerMoved(to: inside, at: afterTheDwell)

    #expect(!engagement.isArmed)

    engagement.timePassed(until: afterTheDwell + armingDwell, pointerAt: inside)

    #expect(engagement.isArmed)
  }

  @Test func aPressInARegionThatTakesNoKeysArmsOnlyAfterADwellOnceItTakesThem() {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    engagement.regionChanged(
      to: region,
      canTakeKeys: false,
      hasOpenedWithoutAClick: false,
      showing: nil,
      pointerAt: outside,
      at: start
    )
    engagement.pointerMoved(to: inside, at: start)

    engagement.pointerPressed(on: inside, at: start)
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: start
    )

    #expect(engagement.isEngaged)
    #expect(!engagement.isArmed)

    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(engagement.isArmed)
  }

  @Test func peekThatOpensUnderAnEngagedPointerKeepsTheMouseAndArmsNothing() {
    var engagement = engagementOnTheEar()

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: nil,
      pointerAt: inside,
      at: start
    )
    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: nil,
      pointerAt: inside,
      at: start
    )

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(engagement.pendingArmingInstant == nil)

    engagement.pointerMoved(to: alsoInside, at: afterTheDwell)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)

    engagement.pointerPressed(on: alsoInside, at: afterTheDwell)

    #expect(engagement.isArmed)
  }

  @Test func aRequestThatOpensUnderAnEngagedPointerGivesTheMouseBackUntilItMoves() {
    var engagement = engagementOnTheEar()

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "first",
      pointerAt: inside,
      at: start
    )

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)

    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed)

    engagement.pointerMoved(to: alsoInside, at: afterTheDwell)

    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
    #expect(engagement.pendingArmingInstant == nil)
  }

  @Test func aRequestThatTakesThePlaceOfPeekDropsThePointerThatHoveredPeek() {
    var engagement = engagementOnTheEar()
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: nil,
      pointerAt: outside,
      at: start
    )
    engagement.pointerMoved(to: inside, at: start)
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)
    #expect(engagement.isArmed)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "first",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
    #expect(!engagement.hasPointerMovedInside)
  }

  @Test func aPanelThatShrinksAwayFromThePointerKeepsItStayingAndNothingElse() {
    var engagement = armedEngagement()
    let shorter = CGRect(x: 100, y: 240, width: 380, height: 100)
    let below = CGPoint(x: 200, y: 150)
    engagement.pointerMoved(to: below, at: afterTheDwell)
    #expect(engagement.isArmed)

    engagement.regionChanged(
      to: shorter,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: below,
      at: afterTheDwell
    )

    #expect(engagement.isPointerStaying)
    #expect(!engagement.isPointerInside)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
    #expect(!engagement.hasPointerMovedInside)

    engagement.pointerMoved(to: CGPoint(x: 201, y: 150), at: afterTheDwell)
    engagement.timePassed(
      until: afterTheDwell + armingDwell + answerPause, pointerAt: CGPoint(x: 201, y: 150))

    #expect(engagement.isPointerStaying)
    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
    #expect(!engagement.hasPointerMovedInside)

    engagement.pointerMoved(to: outside, at: afterTheDwell)
    engagement.pointerMoved(to: below, at: afterTheDwell)

    #expect(!engagement.isPointerStaying)
  }

  @Test func aDetailKeepsTheKeysWhereThePeekItCameFromWasAndAnswersNothingThere() {
    var engagement = armedEngagement()
    let shorter = CGRect(x: 100, y: 240, width: 380, height: 100)
    let below = CGPoint(x: 200, y: 150)
    let alsoBelow = CGPoint(x: 201, y: 150)
    engagement.pointerMoved(to: below, at: afterTheDwell)

    engagement.regionChanged(
      to: shorter,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: true,
      showing: "session",
      pointerAt: below,
      at: afterTheDwell
    )

    #expect(engagement.isArmed)
    #expect(engagement.isKeepingTheKeysWhereThePanelWas)
    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isArmed(for: "session"))

    engagement.pointerMoved(to: alsoBelow, at: afterTheDwell)
    engagement.timePassed(
      until: afterTheDwell + armingDwell + answerPause, pointerAt: alsoBelow)

    #expect(engagement.isArmed)
    #expect(engagement.isKeepingTheKeysWhereThePanelWas)
    #expect(!engagement.canAnswer("session", at: afterTheDwell + armingDwell + answerPause))

    engagement.pointerMoved(to: CGPoint(x: 200, y: 300), at: afterTheDwell + armingDwell)

    #expect(engagement.isArmed)
    #expect(!engagement.isKeepingTheKeysWhereThePanelWas)
    #expect(engagement.isArmed(for: "session"))
  }

  @Test func theKeysKeptWhereAPanelWasGoOnceThePointerLeavesThatPlace() {
    var engagement = armedEngagement()
    let shorter = CGRect(x: 100, y: 240, width: 380, height: 100)
    let below = CGPoint(x: 200, y: 150)
    engagement.pointerMoved(to: below, at: afterTheDwell)
    engagement.regionChanged(
      to: shorter,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: true,
      showing: "session",
      pointerAt: below,
      at: afterTheDwell
    )

    engagement.pointerMoved(to: outside, at: afterTheDwell)

    #expect(!engagement.isArmed)
    #expect(!engagement.isEngaged)

    engagement.pointerMoved(to: below, at: afterTheDwell)
    engagement.timePassed(until: afterTheDwell + armingDwell, pointerAt: below)

    #expect(!engagement.isArmed)
  }

  @Test func aRequestThatTakesThePlaceOfAKeepingDetailTakesNoKey() {
    let shorter = CGRect(x: 100, y: 240, width: 380, height: 100)
    let request = CGRect(x: 100, y: 200, width: 380, height: 140)
    let below = CGPoint(x: 200, y: 150)
    for hasOpenedWithoutAClick in [false, true] {
      var engagement = armedEngagement()
      engagement.pointerMoved(to: below, at: afterTheDwell)
      engagement.regionChanged(
        to: shorter,
        canTakeKeys: true,
        hasOpenedWithoutAClick: false,
        keepsTheKeysWhereItWas: true,
        showing: "session",
        pointerAt: below,
        at: afterTheDwell
      )

      engagement.regionChanged(
        to: request,
        canTakeKeys: true,
        hasOpenedWithoutAClick: hasOpenedWithoutAClick,
        showing: "request",
        pointerAt: below,
        at: afterTheDwell
      )
      let afterThePause = afterTheDwell + armingDwell + answerPause
      engagement.timePassed(until: afterThePause, pointerAt: below)

      #expect(!engagement.isArmed)
      #expect(!engagement.isKeepingTheKeysWhereThePanelWas)
      #expect(!engagement.canAnswer("request", at: afterThePause))
    }
  }

  @Test func aDwellThatStartedWhereAPanelWasArmsNothing() {
    var engagement = engagementOnTheEar()
    let panel = CGRect(x: 300, y: 100, width: 100, height: 240)

    engagement.regionChanged(
      to: panel,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: start
    )

    #expect(engagement.isPointerStaying)
    #expect(!engagement.isEngaged)
    #expect(engagement.pendingArmingInstant == nil)

    engagement.timePassed(until: afterTheDwell + answerPause, pointerAt: inside)

    #expect(!engagement.isArmed)
    #expect(!engagement.hasPointerMovedInside)
  }

  @Test func aPanelThatGrowsBackAroundAStayingPointerTakesNoMouseUntilItMoves() {
    var engagement = armedEngagement()
    let shorter = CGRect(x: 100, y: 240, width: 380, height: 100)
    let below = CGPoint(x: 200, y: 150)
    engagement.pointerMoved(to: below, at: afterTheDwell)
    engagement.regionChanged(
      to: shorter,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: below,
      at: afterTheDwell
    )

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: nil,
      pointerAt: below,
      at: afterTheDwell
    )

    #expect(engagement.isPointerInside)
    #expect(!engagement.hasPointerMovedInside)
    #expect(!engagement.isEngaged)
  }

  @Test func whereAPanelWasIsForgottenOnceThePointerIsInsideThePanelOrThePanelCloses() {
    var engagement = armedEngagement()
    let shorter = CGRect(x: 100, y: 240, width: 380, height: 100)
    let below = CGPoint(x: 200, y: 150)
    let insideTheShorter = CGPoint(x: 200, y: 300)
    engagement.pointerMoved(to: below, at: afterTheDwell)
    engagement.regionChanged(
      to: shorter,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: below,
      at: afterTheDwell
    )

    engagement.pointerMoved(to: insideTheShorter, at: afterTheDwell)
    engagement.pointerMoved(to: below, at: afterTheDwell)

    #expect(!engagement.isPointerStaying)

    var closing = armedEngagement()
    closing.pointerMoved(to: below, at: afterTheDwell)
    closing.regionChanged(
      to: shorter,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: below,
      at: afterTheDwell
    )
    closing.regionChanged(
      to: shorter,
      canTakeKeys: false,
      hasOpenedWithoutAClick: false,
      showing: nil,
      pointerAt: below,
      at: afterTheDwell
    )

    #expect(!closing.isPointerStaying)
  }

  @Test func aPointerThatWasOutsideDoesNotStayWhereAPanelWas() {
    var engagement = armedEngagement()
    let shorter = CGRect(x: 100, y: 240, width: 380, height: 100)
    let below = CGPoint(x: 200, y: 150)
    engagement.pointerMoved(to: outside, at: afterTheDwell)

    engagement.regionChanged(
      to: shorter,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "second",
      pointerAt: outside,
      at: afterTheDwell
    )
    engagement.pointerMoved(to: below, at: afterTheDwell)

    #expect(!engagement.isPointerStaying)
    #expect(!engagement.isEngaged)
    #expect(!engagement.hasPointerMovedInside)

    engagement.timePassed(until: afterTheDwell + armingDwell, pointerAt: below)

    #expect(!engagement.isArmed)
  }

  @Test func aPanelThatOpenedByItselfKeepsAPointerThatEnteredItLater() {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "first",
      pointerAt: outside,
      at: start
    )
    engagement.pointerMoved(to: inside, at: start)

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "first",
      pointerAt: inside,
      at: beforeTheDwell
    )
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(engagement.isArmed)
  }

  @Test func aPanelThatOpensByItselfInPlaceOfAnyOtherDisarms() {
    var engagement = armedEngagement()

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "second",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
    #expect(!engagement.hasPointerMovedInside)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "third",
      pointerAt: inside,
      at: afterTheDwell
    )
    engagement.pointerPressed(on: inside, at: afterTheDwell)

    #expect(engagement.isArmed)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "fourth",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(!engagement.isArmed)
  }

  @Test func aPanelThatReplacesAnotherKeepsThePointerThatArmedIt() {
    var engagement = armedEngagement()

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(engagement.isEngaged)
    #expect(engagement.isArmed)
    #expect(!engagement.canAnswer("second", at: afterTheDwell))
  }

  @Test func aRequestThatTakesThePlaceOfAnotherByItselfDropsTheKeys() {
    var engagement = engagementOutsideTheRegion(hasOpenedWithoutAClick: true)
    engagement.pointerMoved(to: inside, at: start)
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(engagement.isArmed)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: true,
      showing: "second",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(!engagement.isEngaged)
    #expect(!engagement.isArmed)
    #expect(!engagement.canAnswer("second", at: afterTheDwell + answerPause))

    engagement.pointerMoved(to: alsoInside, at: afterTheDwell + answerPause)
    engagement.timePassed(until: afterTheDwell + answerPause + armingDwell, pointerAt: alsoInside)

    #expect(!engagement.isArmed)

    engagement.pointerPressed(on: alsoInside, at: afterTheDwell + answerPause + armingDwell)

    #expect(engagement.isArmed)
    #expect(engagement.canAnswer("second", at: afterTheDwell + answerPause + armingDwell))
  }

  @Test func onlyTheSubjectThatIsShownIsAnsweredAndOnlyWhileArmed() {
    var engagement = engagementOutsideTheRegion()

    #expect(!engagement.canAnswer("first", at: start + answerPause))

    engagement.pointerMoved(to: inside, at: start)

    #expect(!engagement.canAnswer("first", at: start + armingDwell / 2))

    engagement.timePassed(until: start + answerPause, pointerAt: inside)

    #expect(engagement.canAnswer("first", at: start + answerPause))
    #expect(!engagement.canAnswer("second", at: start + answerPause))
  }

  @Test func aRegionThatGrowsDuringTheDwellNeitherArmsNorRestartsIt() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: beforeTheDwell
    )

    #expect(!engagement.isArmed)
    #expect(engagement.pendingArmingInstant == afterTheDwell)
  }

  @Test func aSubjectThatChangesDuringTheDwellPausesTheAnswersAndKeepsTheDwell() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: inside,
      at: beforeTheDwell
    )
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)

    #expect(engagement.isArmed)
    #expect(!engagement.canAnswer("second", at: afterTheDwell))
    #expect(engagement.canAnswer("second", at: beforeTheDwell + answerPause))
  }

  @Test func aSubjectThatChangesPausesTheAnswersAndKeepsTheKeys() {
    var engagement = armedEngagement()

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: inside,
      at: afterTheDwell
    )

    #expect(engagement.isArmed)
    #expect(engagement.hasPointerMovedInside)
    #expect(!engagement.canAnswer("second", at: afterTheDwell))
    #expect(!engagement.canAnswer("second", at: afterTheDwell + answerPause / 2))
    #expect(engagement.canAnswer("second", at: afterTheDwell + answerPause))
  }

  @Test func aSubjectThatChangesAgainDuringThePauseStartsThePauseAgain() {
    var engagement = armedEngagement()
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "second",
      pointerAt: inside,
      at: afterTheDwell
    )

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: afterTheDwell + answerPause / 2
    )

    #expect(!engagement.canAnswer("first", at: afterTheDwell + answerPause))
    #expect(engagement.canAnswer("first", at: afterTheDwell + answerPause / 2 + answerPause))
  }

  @Test func aSubjectThatComesBackPausesTheAnswersAgain() {
    var engagement = armedEngagement()
    engagement.regionChanged(
      to: region,
      canTakeKeys: false,
      hasOpenedWithoutAClick: false,
      showing: nil,
      pointerAt: inside,
      at: afterTheDwell
    )

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: afterTheDwell + answerPause
    )
    engagement.pointerPressed(on: inside, at: afterTheDwell + answerPause)

    #expect(!engagement.canAnswer("first", at: afterTheDwell + answerPause))
    #expect(engagement.canAnswer("first", at: afterTheDwell + answerPause + answerPause))
  }

  @Test func aSubjectThatAppearsPausesTheAnswers() {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)

    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: outside,
      at: start
    )
    engagement.pointerPressed(on: inside, at: start)

    #expect(engagement.isArmed)
    #expect(!engagement.canAnswer("first", at: start))
    #expect(engagement.canAnswer("first", at: start + answerPause))
  }

  @Test func aRegionThatChangesAroundTheSameSubjectPausesNothing() {
    var engagement = armedEngagement()

    engagement.regionChanged(
      to: region.insetBy(dx: 0, dy: -40),
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: start + answerPause
    )

    #expect(engagement.canAnswer("first", at: start + answerPause))
  }

  @Test func aPressDuringThePauseArmsWithoutAnswering() {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)

    engagement.pointerPressed(on: inside, at: start)

    #expect(engagement.isArmed)
    #expect(!engagement.canAnswer("first", at: start))
  }

  @Test func onlyTheTopRowOfPointsInsideTheRegionIsItsTopEdge() {
    let engagement = engagementOutsideTheRegion()

    #expect(engagement.isOnTheTopEdge(CGPoint(x: 200, y: region.maxY)))
    #expect(engagement.isOnTheTopEdge(CGPoint(x: 200, y: region.maxY - 0.5)))
    #expect(engagement.isOnTheTopEdge(CGPoint(x: 200, y: region.maxY - 1)))
    #expect(!engagement.isOnTheTopEdge(CGPoint(x: 200, y: region.maxY - 2)))
    #expect(!engagement.isOnTheTopEdge(CGPoint(x: region.minX - 1, y: region.maxY)))
    #expect(!engagement.isOnTheTopEdge(CGPoint(x: region.maxX, y: region.maxY)))
  }

  @Test func theBandOfTheEarIsTheDepthOfTheNotchFromTheTopOfTheRegion() {
    let engagement = engagementOutsideTheRegion()

    #expect(engagement.isNearTheTop(CGPoint(x: 200, y: region.maxY - 31), within: 32))
    #expect(engagement.isNearTheTop(CGPoint(x: 200, y: region.maxY - 32), within: 32))
    #expect(!engagement.isNearTheTop(CGPoint(x: 200, y: region.maxY - 33), within: 32))
    #expect(!engagement.isNearTheTop(CGPoint(x: region.maxX + 1, y: region.maxY), within: 32))
  }

  @Test func withoutARegionNothingIsTheTopEdge() {
    let engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)

    #expect(!engagement.isOnTheTopEdge(CGPoint(x: 200, y: region.maxY)))
  }

  @Test func aPressOnTheTopEdgeArmsAtOnceLikeAPressInside() {
    var engagement = engagementOutsideTheRegion()
    let topEdge = CGPoint(x: 200, y: region.maxY)
    engagement.pointerMoved(to: topEdge, at: start)

    engagement.pointerPressed(on: topEdge, at: start)

    #expect(engagement.isEngaged)
    #expect(engagement.isArmed)
  }

  private func engagementOnTheEar() -> PointerEngagement {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    engagement.regionChanged(
      to: region,
      canTakeKeys: false,
      hasOpenedWithoutAClick: false,
      showing: nil,
      pointerAt: outside,
      at: start
    )
    engagement.pointerMoved(to: inside, at: start)
    return engagement
  }

  private func engagementOutsideTheRegion(
    hasOpenedWithoutAClick: Bool = false
  ) -> PointerEngagement {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: hasOpenedWithoutAClick,
      showing: "first",
      pointerAt: outside,
      at: start
    )
    return engagement
  }

  private func engagementRestingInsideTheRegion() -> PointerEngagement {
    var engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    engagement.regionChanged(
      to: region,
      canTakeKeys: true,
      hasOpenedWithoutAClick: false,
      showing: "first",
      pointerAt: inside,
      at: start
    )
    return engagement
  }

  private func armedEngagement() -> PointerEngagement {
    var engagement = engagementOutsideTheRegion()
    engagement.pointerMoved(to: inside, at: start)
    engagement.timePassed(until: afterTheDwell, pointerAt: inside)
    return engagement
  }
}
