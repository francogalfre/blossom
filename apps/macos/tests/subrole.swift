import AppKit
import Testing

@testable import Platform

@MainActor
struct NotchPanelSubroleTests {
  @Test func thePanelIsAWindowOfNoKnownKindSoTilingManagersLeaveItAlone() {
    let panel = NotchPanel(
      armingDwell: 0.4,
      answerPause: 0.5,
      restDelay: 0.15,
      leaveDelay: 0.3,
      swipeAxisLock: 4,
      swipeDominance: 1.5,
      swipeDistance: 16
    ) { _ in }

    #expect(panel.accessibilityRole() == .window)
    #expect(panel.accessibilitySubrole() == .unknown)
  }
}
