import AppKit
import Carbon.HIToolbox

public enum ShortcutOutcome: Equatable, Sendable {
  case recorded(RecordedShortcut)
  case refused
  case cancelled

  private static let modifiers: NSEvent.ModifierFlags = [.command, .control, .option, .shift]
  private static let modifiersOfAShortcut: NSEvent.ModifierFlags = [.command, .control, .option]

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
    let key = ShortcutKeys.names[Int(keyCode)] ?? characters.uppercased()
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
