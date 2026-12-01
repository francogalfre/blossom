import AppKit
import Carbon.HIToolbox

struct ReservedShortcut {
  let keyCode: UInt16
  let modifiers: NSEvent.ModifierFlags

  static func bySystem() -> [ReservedShortcut] {
    var hotKeys: Unmanaged<CFArray>?
    guard
      CopySymbolicHotKeys(&hotKeys) == noErr,
      let entries = hotKeys?.takeRetainedValue() as? [[String: Any]]
    else { return [] }
    return entries.compactMap { entry in
      guard
        entry[kHISymbolicHotKeyEnabled as String] as? Bool == true,
        let keyCode = (entry[kHISymbolicHotKeyCode as String] as? Int)
          .flatMap({ UInt16(exactly: $0) }),
        let carbonModifiers = entry[kHISymbolicHotKeyModifiers as String] as? Int
      else { return nil }
      return ReservedShortcut(keyCode: keyCode, modifiers: modifiers(fromCarbon: carbonModifiers))
    }
  }

  static func modifiers(fromCarbon carbonModifiers: Int) -> NSEvent.ModifierFlags {
    let pairs: [(Int, NSEvent.ModifierFlags)] = [
      (cmdKey, .command),
      (controlKey, .control),
      (optionKey, .option),
      (shiftKey, .shift),
    ]
    return pairs.reduce(into: []) { modifiers, pair in
      if carbonModifiers & pair.0 != 0 {
        modifiers.insert(pair.1)
      }
    }
  }
}
