import AppKit
import Carbon.HIToolbox
import Testing

@testable import Platform

@MainActor
struct EscapeTests {
  struct Held: CustomTestStringConvertible, Sendable {
    let situation: String
    let subjects: [String?]
    let answerPause: TimeInterval

    var testDescription: String { situation }
  }

  private static let region = CGRect(x: -5000, y: -5000, width: 10, height: 10)
  nonisolated private static let heldPanels = [
    Held(situation: "the command bar", subjects: [nil], answerPause: 0),
    Held(situation: "a request it opened", subjects: [nil, "request"], answerPause: 0),
    Held(situation: "the pause of that request", subjects: [nil, "request"], answerPause: 60),
    Held(situation: "a detail it opened", subjects: [nil, "session"], answerPause: 0),
    Held(situation: "peek after back", subjects: [nil, "session", nil], answerPause: 0),
    Held(situation: "the panel of a plugin it opened", subjects: [nil, "plugin"], answerPause: 0),
    Held(
      situation: "the request after the one it opened", subjects: [nil, "first", "second"],
      answerPause: 0),
  ]

  @Test(arguments: heldPanels)
  func escAndTheLeftArrowAreTakenWhereverTheNotchHasTheKeyboard(held: Held) {
    var escapes = 0
    var backs = 0
    var keys = 0
    let panel = panel(holding: held)
    panel.onEscapePressed = { escapes += 1 }
    panel.onLeftArrowPressed = {
      backs += 1
      return true
    }
    panel.onKeyPressed = { _ in
      keys += 1
      return false
    }

    for modifiers in [[], .shift, .command] as [NSEvent.ModifierFlags] {
      #expect(panel.takes(press(kVK_Escape, modifiers: modifiers)))
      #expect(panel.takes(press(kVK_LeftArrow, modifiers: modifiers)))
    }

    #expect(escapes == 3)
    #expect(backs == 3)
    #expect(keys == 0)
  }

  @Test func aHeldEscOrLeftArrowStepsBackOnce() {
    var escapes = 0
    var backs = 0
    let panel = panel(holding: Self.heldPanels[0])
    panel.onEscapePressed = { escapes += 1 }
    panel.onLeftArrowPressed = {
      backs += 1
      return true
    }

    #expect(panel.takes(press(kVK_Escape)))
    #expect(panel.takes(press(kVK_Escape, isARepeat: true)))
    #expect(panel.takes(press(kVK_LeftArrow)))
    #expect(panel.takes(press(kVK_LeftArrow, isARepeat: true)))

    #expect(escapes == 1)
    #expect(backs == 1)
  }

  @Test func aHeldArrowKeepsMovingTheSelectionAndAHeldLetterActsOnce() {
    var pressed = 0
    let panel = panel(holding: Self.heldPanels[1])
    panel.onKeyPressed = { _ in
      pressed += 1
      return true
    }

    for keyCode in [kVK_DownArrow, kVK_UpArrow, kVK_ANSI_A] {
      #expect(panel.takes(press(keyCode)))
      #expect(panel.takes(press(keyCode, isARepeat: true)))
      #expect(panel.takes(press(keyCode, isARepeat: true)))
    }

    #expect(pressed == 7)
  }

  @Test func theLeftArrowGoesOnToTheQueryWhenTheNotchLetsItGo() {
    let panel = panel(holding: Self.heldPanels[0])
    panel.onLeftArrowPressed = { false }

    #expect(!panel.takes(press(kVK_LeftArrow)))
  }

  @Test func aPanelWithoutTheKeyboardNeverSeesEsc() {
    var escapes = 0
    let panel = NotchPanel(
      armingDwell: 0, answerPause: 0, restDelay: 0, leaveDelay: 0, swipeAxisLock: 4,
      swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }
    panel.onEscapePressed = { escapes += 1 }
    panel.interact(
      within: Self.region,
      canTakeKeys: true,
      takesTheKeyboard: false,
      hasOpenedWithoutAClick: true,
      keepsTheKeysWhereItWas: false,
      showing: "request"
    )

    #expect(panel.takes(press(kVK_Escape)))
    #expect(escapes == 0)
  }

  @Test func everyKeyGoesToTheTextBeingEditedAndNoneAnswers() {
    var escapes = 0
    var keys = 0
    let panel = panel(holding: Self.heldPanels[1])
    let field = NSTextView()
    panel.contentView = field
    panel.makeFirstResponder(field)
    panel.onEscapePressed = { escapes += 1 }
    panel.onKeyPressed = { _ in
      keys += 1
      return true
    }

    for keyCode in [kVK_Escape, kVK_ANSI_1, kVK_ANSI_A, kVK_Tab, kVK_UpArrow, kVK_LeftArrow] {
      #expect(!panel.takes(press(keyCode)))
    }

    panel.makeFirstResponder(nil)

    #expect(panel.takes(press(kVK_Escape)))
    #expect(panel.takes(press(kVK_ANSI_1)))
    #expect(escapes == 1)
    #expect(keys == 1)
  }

  @Test func aKeyThatAnswersNothingIsLeftToTheViews() {
    let panel = panel(holding: Self.heldPanels[0])
    panel.onKeyPressed = { _ in false }

    #expect(!panel.takes(press(kVK_ANSI_X)))
  }

  private func panel(holding held: Held) -> NotchPanel {
    let panel = NotchPanel(
      armingDwell: 0,
      answerPause: held.answerPause,
      restDelay: 0,
      leaveDelay: 0, swipeAxisLock: 4, swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }
    for (index, subject) in held.subjects.enumerated() {
      panel.interact(
        within: Self.region,
        canTakeKeys: true,
        takesTheKeyboard: index == 0,
        hasOpenedWithoutAClick: false,
        keepsTheKeysWhereItWas: false,
        showing: subject
      )
    }
    return panel
  }

  private func press(
    _ keyCode: Int,
    modifiers: NSEvent.ModifierFlags = [],
    isARepeat: Bool = false
  ) -> NSEvent {
    NSEvent.keyEvent(
      with: .keyDown,
      location: .zero,
      modifierFlags: modifiers,
      timestamp: 0,
      windowNumber: 0,
      context: nil,
      characters: "",
      charactersIgnoringModifiers: "",
      isARepeat: isARepeat,
      keyCode: UInt16(keyCode)
    )!
  }
}
