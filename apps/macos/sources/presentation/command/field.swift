import AppKit

final class QueryTextField: NSTextField {
  private static let editingActions: [String: Selector] = [
    "x": #selector(NSText.cut(_:)),
    "c": #selector(NSText.copy(_:)),
    "v": #selector(NSText.paste(_:)),
    "a": #selector(NSResponder.selectAll(_:)),
  ]

  override func viewDidMoveToWindow() {
    super.viewDidMoveToWindow()
    window?.makeFirstResponder(self)
    (currentEditor() as? NSTextView)?.insertionPointColor = NSColor(ThemeColors.text)
  }

  override func performKeyEquivalent(with event: NSEvent) -> Bool {
    let modifiers = event.modifierFlags.intersection([.command, .control, .option, .shift])
    guard
      modifiers == .command,
      let key = event.charactersIgnoringModifiers?.lowercased(),
      let action = Self.editingActions[key],
      let editor = currentEditor()
    else {
      return super.performKeyEquivalent(with: event)
    }
    return NSApp.sendAction(action, to: editor, from: self)
  }
}
