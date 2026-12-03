import AppKit

final class LineTextField: NSTextField {
  override func viewDidMoveToWindow() {
    super.viewDidMoveToWindow()
    window?.makeFirstResponder(self)
    guard let editor = currentEditor() as? NSTextView else { return }
    editor.insertionPointColor = NSColor(ThemeColors.text)
    TypedText.typeOnlyWhatIsTyped(in: editor)
  }

  override func performKeyEquivalent(with event: NSEvent) -> Bool {
    guard let action = TypedText.editingAction(of: event), let editor = currentEditor() else {
      return super.performKeyEquivalent(with: event)
    }
    return NSApp.sendAction(action, to: editor, from: self)
  }
}
