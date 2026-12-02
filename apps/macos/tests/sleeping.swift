import AppKit
import Testing

@testable import Platform

@MainActor
struct NotchPanelSleepingTests {
  private let farFromEveryScreen = CGRect(x: -30000, y: -30000, width: 120, height: 32)

  @Test func aPanelThatCannotBeSeenWatchesNothingAndWaitsForNothing() {
    let panel = panelWithARegion()

    #expect(panel.isWatchingThePointer)

    panel.visibilityChanged(canBeSeen: false)

    #expect(!panel.isWatchingThePointer)
    #expect(!panel.isWaitingForTheDwell)
  }

  @Test func aRegionThatChangesWhileItCannotBeSeenStartsNothing() {
    let panel = panelWithARegion()
    panel.visibilityChanged(canBeSeen: false)

    panel.interact(
      within: CGRect(x: 0, y: 0, width: 300, height: 200),
      canTakeKeys: true,
      takesTheKeyboard: false,
      hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: false,
      showing: "first"
    )

    #expect(!panel.isWatchingThePointer)
    #expect(!panel.isWaitingForTheDwell)
  }

  @Test func aPanelThatCanBeSeenAgainWatchesThePointerAgain() {
    let panel = panelWithARegion()
    panel.visibilityChanged(canBeSeen: false)

    panel.visibilityChanged(canBeSeen: true)

    #expect(panel.isWatchingThePointer)
  }

  private func panelWithARegion() -> NotchPanel {
    let panel = NotchPanel(
      armingDwell: 0.4,
      answerPause: 0.5,
      restDelay: 0.15,
      leaveDelay: 0.3,
      swipeAxisLock: 4,
      swipeDominance: 1.5,
      swipeDistance: 16
    ) { _ in }
    panel.setFrame(farFromEveryScreen, display: false)
    panel.interact(
      within: CGRect(x: 0, y: 0, width: 120, height: 32),
      canTakeKeys: false,
      takesTheKeyboard: false,
      hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: false,
      showing: nil
    )
    return panel
  }
}
