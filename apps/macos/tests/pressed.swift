import AppKit
import Carbon.HIToolbox
import Testing

@testable import Platform

struct PressedKeyTests {
  @Test func aKeyOfTheRowOfDigitsOrOfTheKeypadSaysItsPlace() {
    let frenchOne = pressed(kVK_ANSI_1, typed: "&")
    let keypadThree = pressed(kVK_ANSI_Keypad3, typed: "3")
    let letter = pressed(kVK_ANSI_Q, typed: "a")

    #expect(frenchOne.digitPosition == 1)
    #expect(keypadThree.digitPosition == 3)
    #expect(letter.digitPosition == nil)
  }

  @Test func shiftIsHeldApartFromCommandControlAndOption() {
    let shifted = pressed(kVK_ANSI_A, typed: "A", modifiers: .shift)
    let commanded = pressed(kVK_ANSI_A, typed: "a", modifiers: [.command])
    let optioned = pressed(kVK_ANSI_A, typed: "å", modifiers: [.option, .shift])

    #expect(shifted.holdsShift && !shifted.holdsAnotherModifier)
    #expect(!commanded.holdsShift && commanded.holdsAnotherModifier)
    #expect(optioned.holdsShift && optioned.holdsAnotherModifier)
  }

  @Test func theLatinLetterIsReadForTheKeyThatWasPressed() {
    let russian = PressedKey(
      keyCode: UInt16(kVK_ANSI_A),
      typed: "ф",
      modifiers: [],
      latin: { $0 == UInt16(kVK_ANSI_A) ? "a" : nil }
    )

    #expect(russian.latin == "a")
    #expect(russian.typed == "ф")
  }

  private func pressed(
    _ keyCode: Int,
    typed: String,
    modifiers: NSEvent.ModifierFlags = []
  ) -> PressedKey {
    PressedKey(keyCode: UInt16(keyCode), typed: typed, modifiers: modifiers, latin: { _ in nil })
  }
}
