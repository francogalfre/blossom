import AppKit
import Carbon.HIToolbox

public struct PressedKey {
  public let typed: String
  public let latin: String?
  public let digitPosition: UInt8?
  public let holdsShift: Bool
  public let holdsAnotherModifier: Bool

  static let digitPositions: [Int: UInt8] = [
    kVK_ANSI_0: 0, kVK_ANSI_1: 1, kVK_ANSI_2: 2, kVK_ANSI_3: 3, kVK_ANSI_4: 4,
    kVK_ANSI_5: 5, kVK_ANSI_6: 6, kVK_ANSI_7: 7, kVK_ANSI_8: 8, kVK_ANSI_9: 9,
    kVK_ANSI_Keypad0: 0, kVK_ANSI_Keypad1: 1, kVK_ANSI_Keypad2: 2, kVK_ANSI_Keypad3: 3,
    kVK_ANSI_Keypad4: 4, kVK_ANSI_Keypad5: 5, kVK_ANSI_Keypad6: 6, kVK_ANSI_Keypad7: 7,
    kVK_ANSI_Keypad8: 8, kVK_ANSI_Keypad9: 9,
  ]

  init(
    keyCode: UInt16,
    typed: String,
    modifiers: NSEvent.ModifierFlags,
    latin: (UInt16) -> String?
  ) {
    self.typed = typed
    self.latin = latin(keyCode)
    digitPosition = Self.digitPositions[Int(keyCode)]
    holdsShift = modifiers.contains(.shift)
    holdsAnotherModifier = !modifiers.isDisjoint(with: [.command, .control, .option])
  }

  static func of(_ event: NSEvent) -> PressedKey {
    PressedKey(
      keyCode: event.keyCode,
      typed: event.charactersIgnoringModifiers ?? "",
      modifiers: event.modifierFlags.intersection(.deviceIndependentFlagsMask),
      latin: ShortcutKeys.typedOnTheLatinLayout
    )
  }
}
