import AppKit

final class LineTextField: NSTextField {
  var isFocusedWhenShown = true

  override func viewDidMoveToWindow() {
    super.viewDidMoveToWindow()
    guard isFocusedWhenShown else { return }
    window?.makeFirstResponder(self)
  }

  override func becomeFirstResponder() -> Bool {
    let hasBecome = super.becomeFirstResponder()
    if hasBecome, let editor = currentEditor() as? NSTextView {
      editor.insertionPointColor = NSColor(ThemeColors.text)
      TypedText.typeOnlyWhatIsTyped(in: editor)
    }
    return hasBecome
  }

  override func performKeyEquivalent(with event: NSEvent) -> Bool {
    guard let action = TypedText.editingAction(of: event), let editor = currentEditor() else {
      return super.performKeyEquivalent(with: event)
    }
    return NSApp.sendAction(action, to: editor, from: self)
  }
}
