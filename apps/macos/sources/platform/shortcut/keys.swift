import Carbon.HIToolbox
import Foundation

public enum ShortcutKeys {
  static let names: [Int: String] = [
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

  private static let virtualKeyCodes: Range<UInt16> = 0..<128

  public static func codeOnTheCurrentLayout(of key: String) -> UInt16? {
    let layout = currentLayout()
    return code(of: key) { keyCode, holdsShift in
      layout.flatMap { typed(keyCode, holdsShift: holdsShift, on: $0) }
    }
  }

  static func typedOnTheLatinLayout(_ keyCode: UInt16) -> String? {
    guard
      let latin = TISCopyCurrentASCIICapableKeyboardLayoutInputSource()?.takeRetainedValue(),
      let layout = layoutData(of: latin)
    else { return nil }
    return typed(keyCode, holdsShift: false, on: layout)
  }

  static func code(of key: String, typing: (UInt16, Bool) -> String?) -> UInt16? {
    if let named = names.first(where: { $0.value == key }) {
      return UInt16(named.key)
    }
    return virtualKeyCodes.first { keyCode in
      [false, true].contains { holdsShift in
        typing(keyCode, holdsShift)?.uppercased() == key
      }
    }
  }

  private static func currentLayout() -> Data? {
    TISCopyCurrentKeyboardLayoutInputSource().flatMap { layoutData(of: $0.takeRetainedValue()) }
  }

  private static func layoutData(of source: TISInputSource) -> Data? {
    guard let property = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData)
    else { return nil }
    return Unmanaged<CFData>.fromOpaque(property).takeUnretainedValue() as Data
  }

  private static func typed(_ keyCode: UInt16, holdsShift: Bool, on layout: Data) -> String? {
    layout.withUnsafeBytes { bytes -> String? in
      guard let keyboard = bytes.baseAddress?.assumingMemoryBound(to: UCKeyboardLayout.self)
      else { return nil }
      var deadKeyState: UInt32 = 0
      var characters = [UniChar](repeating: 0, count: 4)
      var length = 0
      let status = UCKeyTranslate(
        keyboard,
        keyCode,
        UInt16(kUCKeyActionDisplay),
        holdsShift ? UInt32(shiftKey >> 8) : 0,
        UInt32(LMGetKbdType()),
        OptionBits(kUCKeyTranslateNoDeadKeysMask),
        &deadKeyState,
        characters.count,
        &length,
        &characters
      )
      guard status == noErr, length > 0 else { return nil }
      return String(utf16CodeUnits: characters, count: length)
    }
  }
}
