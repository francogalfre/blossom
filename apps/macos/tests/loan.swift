import AppKit
import Testing

@testable import Platform

@MainActor
struct KeyboardLoanTests {
  private let settingsWindow = SettingsWindow(title: "Blossom Settings", size: .zero)
  private let notchPanel = NotchPanel(armingDwell: 0, answerPause: 0) {}

  @Test func aWindowOfTheActiveAppGetsTheKeyboardBackOnce() {
    var loan = KeyboardLoan()

    loan.take(from: settingsWindow, isApplicationActive: true, for: notchPanel)

    #expect(loan.giveBack() === settingsWindow)
    #expect(loan.giveBack() == nil)
  }

  @Test func theWindowOfAnotherAppIsNotOursToMakeKey() {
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

  @Test func aLenderThatIsGoneGetsNothingBack() {
    var loan = KeyboardLoan()
    autoreleasepool {
      let closed = NSWindow()
      closed.isReleasedWhenClosed = false
      loan.take(from: closed, isApplicationActive: true, for: notchPanel)
    }

    #expect(loan.giveBack() == nil)
  }
}
