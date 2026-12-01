import AppKit
import Carbon.HIToolbox

public enum ShortcutOutcome: Equatable, Sendable {
  case recorded(RecordedShortcut)
  case refused
  case cancelled

  private static let modifiers: NSEvent.ModifierFlags = [.command, .control, .option, .shift]
  private static let modifiersOfAShortcut: NSEvent.ModifierFlags = [.command, .control, .option]
  private static let namedKeys: [Int: String] = [
    kVK_Space: "Space",
    kVK_Return: "↩",
    kVK_Tab: "⇥",
    kVK_Delete: "⌫",
    kVK_Escape: "⎋",
    kVK_LeftArrow: "←",
    kVK_RightArrow: "→",
    kVK_UpArrow: "↑",
    kVK_DownArrow: "↓",
    kVK_F1: "F1",
    kVK_F2: "F2",
    kVK_F3: "F3",
    kVK_F4: "F4",
    kVK_F5: "F5",
    kVK_F6: "F6",
    kVK_F7: "F7",
    kVK_F8: "F8",
    kVK_F9: "F9",
    kVK_F10: "F10",
    kVK_F11: "F11",
    kVK_F12: "F12",
  ]

  init?(
    keyCode: UInt16,
    characters: String,
    modifiers: NSEvent.ModifierFlags,
    reserved: [ReservedShortcut]
  ) {
    let held = modifiers.intersection(Self.modifiers)
    if Int(keyCode) == kVK_Escape, held.isEmpty {
      self = .cancelled
      return
    }
    let key = Self.namedKeys[Int(keyCode)] ?? characters.uppercased()
    let canBeShown = key.unicodeScalars.allSatisfy { scalar in
      scalar.properties.generalCategory != .privateUse
        && scalar.properties.generalCategory != .control
    }
    guard !held.isDisjoint(with: Self.modifiersOfAShortcut), !key.isEmpty, canBeShown else {
      return nil
    }
    guard !reserved.contains(where: { $0.keyCode == keyCode && $0.modifiers == held }) else {
      self = .refused
      return
    }
    self = .recorded(
      RecordedShortcut(
        key: key,
        holdsCommand: held.contains(.command),
        holdsControl: held.contains(.control),
        holdsOption: held.contains(.option),
        holdsShift: held.contains(.shift)
      )
    )
  }
}
