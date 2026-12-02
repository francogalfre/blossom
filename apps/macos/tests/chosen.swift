import AppKit
import Testing

@testable import Platform

@MainActor
struct ChosenRequestTests {
  private let region = CGRect(x: -5000, y: -5000, width: 10, height: 10)

  @Test func aRequestOpenedFromTheBarAnswersItsOwnKeysWithoutThePointer() {
    let panel = panel()
    show(on: panel, takesTheKeyboard: true, hasOpenedWithoutAClick: false, subject: nil)

    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: false, subject: "first")

    #expect(panel.isArmed(for: "first"))
    #expect(panel.canAnswer("first"))
    #expect(!panel.canAnswer("second"))
  }

  @Test func aRequestThatTakesThePlaceOfTheChosenOneByItselfAnswersNoKey() {
    let panel = panel()
    show(on: panel, takesTheKeyboard: true, hasOpenedWithoutAClick: false, subject: nil)
    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: false, subject: "first")

    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: true, subject: "second")

    #expect(!panel.isArmed(for: "second"))
    #expect(!panel.canAnswer("second"))
  }

  @Test func theRequestAfterTheChosenOneAnswersNoKeyWithoutThePointer() {
    let panel = panel()
    show(on: panel, takesTheKeyboard: true, hasOpenedWithoutAClick: false, subject: nil)
    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: false, subject: "first")

    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: false, subject: "second")

    #expect(!panel.isArmed(for: "second"))
    #expect(!panel.canAnswer("second"))
  }

  @Test func theBarOpenedAgainChoosesAgain() {
    let panel = panel()
    show(on: panel, takesTheKeyboard: true, hasOpenedWithoutAClick: false, subject: nil)
    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: false, subject: "first")

    show(on: panel, takesTheKeyboard: true, hasOpenedWithoutAClick: false, subject: nil)
    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: false, subject: "second")

    #expect(panel.canAnswer("second"))
    #expect(!panel.canAnswer("first"))
  }

  @Test func aRequestThatOpensByItselfWithoutTheBarAnswersNoKey() {
    let panel = panel()

    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: true, subject: "first")

    #expect(!panel.isArmed(for: "first"))
    #expect(!panel.canAnswer("first"))
  }

  @Test func theBarHoldsTheKeysThroughThePauseOfTheRequestItOpens() {
    let panel = panel(answerPause: 60)
    show(on: panel, takesTheKeyboard: true, hasOpenedWithoutAClick: false, subject: nil)

    show(on: panel, takesTheKeyboard: false, hasOpenedWithoutAClick: false, subject: "first")

    #expect(panel.isArmed(for: "first"))
    #expect(!panel.canAnswer("first"))
  }

  private func panel(answerPause: TimeInterval = 0) -> NotchPanel {
    NotchPanel(
      armingDwell: 0, answerPause: answerPause, restDelay: 0, leaveDelay: 0, swipeAxisLock: 4,
      swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }
  }

  private func show(
    on panel: NotchPanel,
    takesTheKeyboard: Bool,
    hasOpenedWithoutAClick: Bool,
    subject: String?
  ) {
    panel.interact(
      within: region,
      canTakeKeys: true,
      takesTheKeyboard: takesTheKeyboard,
      hasOpenedWithoutAClick: hasOpenedWithoutAClick,
      keepsTheKeysWhereItWas: false,
      showing: subject
    )
  }
}
