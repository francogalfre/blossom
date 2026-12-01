import AppKit
import Carbon.HIToolbox
import Testing

@testable import Platform

struct ShortcutOutcomeTests {
  private let spotlight = ReservedShortcut(keyCode: UInt16(kVK_Space), modifiers: .command)

  @Test func aKeyWithOptionIsRecordedUnderItsName() {
    let outcome = press(kVK_Space, typing: " ", holding: .option)

    #expect(outcome == .recorded(shortcut("Space", holdsOption: true)))
  }

  @Test func aLetterIsRecordedInUpperCaseWithEveryModifierHeld() {
    let outcome = press(kVK_ANSI_K, typing: "k", holding: [.command, .shift])

    #expect(outcome == .recorded(shortcut("K", holdsCommand: true, holdsShift: true)))
  }

  @Test func aKeyWithoutCommandControlOrOptionKeepsWaiting() {
    #expect(press(kVK_ANSI_A, typing: "a", holding: []) == nil)
    #expect(press(kVK_ANSI_A, typing: "A", holding: .shift) == nil)
  }

  @Test func escapeAloneCancelsAndWithAModifierIsAShortcut() {
    #expect(press(kVK_Escape, typing: "\u{1B}", holding: []) == .cancelled)
    #expect(
      press(kVK_Escape, typing: "\u{1B}", holding: .control)
        == .recorded(shortcut("⎋", holdsControl: true))
    )
  }

  @Test func aShortcutTheSystemUsesIsRefused() {
    #expect(press(kVK_Space, typing: " ", holding: .command) == .refused)
    #expect(
      press(kVK_Space, typing: " ", holding: [.command, .shift])
        == .recorded(shortcut("Space", holdsCommand: true, holdsShift: true))
    )
  }

  @Test func locksAndTheFunctionKeyAreNotPartOfAShortcut() {
    #expect(press(kVK_Space, typing: " ", holding: [.command, .capsLock, .function]) == .refused)
    #expect(
      press(kVK_F5, typing: "", holding: [.option, .function])
        == .recorded(shortcut("F5", holdsOption: true))
    )
  }

  @Test func aKeyThatCannotBeShownKeepsWaiting() {
    #expect(press(kVK_Home, typing: "\u{F729}", holding: [.option, .function]) == nil)
    #expect(press(kVK_ANSI_KeypadEnter, typing: "\u{03}", holding: .command) == nil)
  }

  @Test func theModifiersOfTheSystemAreReadAsThoseOfAnEvent() {
    #expect(ReservedShortcut.modifiers(fromCarbon: cmdKey | shiftKey) == [.command, .shift])
    #expect(ReservedShortcut.modifiers(fromCarbon: optionKey | controlKey) == [.option, .control])
    #expect(ReservedShortcut.modifiers(fromCarbon: 0).isEmpty)
  }

  private func press(
    _ keyCode: Int,
    typing characters: String,
    holding modifiers: NSEvent.ModifierFlags
  ) -> ShortcutOutcome? {
    ShortcutOutcome(
      keyCode: UInt16(keyCode),
      characters: characters,
      modifiers: modifiers,
      reserved: [spotlight]
    )
  }

  private func shortcut(
    _ key: String,
    holdsCommand: Bool = false,
    holdsControl: Bool = false,
    holdsOption: Bool = false,
    holdsShift: Bool = false
  ) -> RecordedShortcut {
    RecordedShortcut(
      key: key,
      holdsCommand: holdsCommand,
      holdsControl: holdsControl,
      holdsOption: holdsOption,
      holdsShift: holdsShift
    )
  }
}
