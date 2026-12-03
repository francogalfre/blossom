import AppKit
import Testing

@testable import Platform

@MainActor
struct NotchPanelMovingTests {
  private let canvas = CGSize(width: 720, height: 400)
  private let farFromEveryScreen = CGRect(x: -30000, y: -30000, width: 190, height: 32)
  private let farFromEveryScreenElsewhere = CGRect(x: -20000, y: -30000, width: 190, height: 32)

  @Test func movingToAnotherScreenHidesThePanelUntilTheNextTurnOfTheLoop() async throws {
    let panel = transparentPanel()
    panel.place(over: farFromEveryScreen, canvas: canvas)

    #expect(panel.isVisible)

    panel.place(over: farFromEveryScreenElsewhere, canvas: canvas)

    #expect(!panel.isVisible)
    #expect(panel.frame.midX == farFromEveryScreenElsewhere.midX)

    try await Eventually.wait { panel.isVisible }

    #expect(panel.isVisible)
    panel.orderOut(nil)
  }

  @Test func movingOnTheSameScreenKeepsThePanelShown() {
    let panel = transparentPanel()
    panel.place(over: farFromEveryScreen, canvas: canvas)

    panel.place(over: farFromEveryScreen.insetBy(dx: -10, dy: 0), canvas: canvas)

    #expect(panel.isVisible)
    panel.orderOut(nil)
  }

  private func transparentPanel() -> NotchPanel {
    let panel = NotchPanel(
      armingDwell: 0.4,
      answerPause: 0.5,
      restDelay: 0.15,
      leaveDelay: 0.3,
      swipeAxisLock: 4,
      swipeDominance: 1.5,
      swipeDistance: 16
    ) { _ in }
    panel.alphaValue = 0
    return panel
  }
}
