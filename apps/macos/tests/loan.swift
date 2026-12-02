import AppKit
import Testing

@testable import Platform

@MainActor
struct KeyboardLoanTests {
  private let settingsWindow = SettingsWindow(title: "Blossom Settings", size: .zero)
  private let notchPanel = NotchPanel(
    armingDwell: 0,
    answerPause: 0,
    restDelay: 0,
    leaveDelay: 0, swipeAxisLock: 4, swipeDominance: 1.5, swipeDistance: 16
  ) { _ in }

  @Test func aWindowOfTheActiveAppGetsTheKeyboardBackOnce() {
    var loan = KeyboardLoan()

    loan.take(from: settingsWindow, isApplicationActive: true, for: notchPanel)

    #expect(loan.giveBack() === settingsWindow)
    #expect(loan.giveBack() == nil)
  }

  @Test func nothingIsRememberedWhileBlossomIsNotTheActiveApp() {
    var loan = KeyboardLoan()

    loan.take(from: nil, isApplicationActive: false, for: notchPanel)
    #expect(loan.giveBack() == nil)

    loan.take(from: settingsWindow, isApplicationActive: false, for: notchPanel)
    #expect(loan.giveBack() == nil)
  }

  @Test func thePanelDoesNotLendToItself() {
    var loan = KeyboardLoan()

    loan.take(from: notchPanel, isApplicationActive: true, for: notchPanel)

    #expect(loan.giveBack() == nil)
  }

  @Test func aLaterLoanForgetsTheEarlierLender() {
    var loan = KeyboardLoan()
    loan.take(from: settingsWindow, isApplicationActive: true, for: notchPanel)

    loan.take(from: nil, isApplicationActive: false, for: notchPanel)

    #expect(loan.giveBack() == nil)
  }

  @Test func aLenderThatWasReleasedGetsNothingBack() {
    var loan = KeyboardLoan()
    autoreleasepool {
      loan.take(from: NSWindow(), isApplicationActive: true, for: notchPanel)
    }

    #expect(loan.giveBack() == nil)
  }
}
