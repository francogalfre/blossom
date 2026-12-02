import Bridge

extension Shortcut {
  var modifierSymbols: [String] {
    [
      (holdsControl, "⌃"),
      (holdsOption, "⌥"),
      (holdsShift, "⇧"),
      (holdsCommand, "⌘"),
    ]
    .filter(\.0)
    .map(\.1)
  }

  var spokenKeys: String {
    let names = [
      (holdsControl, String(localized: "Control")),
      (holdsOption, String(localized: "Option")),
      (holdsShift, String(localized: "Shift")),
      (holdsCommand, String(localized: "Command")),
    ]
    return (names.filter(\.0).map(\.1) + [key]).joined(separator: " ")
  }
}
