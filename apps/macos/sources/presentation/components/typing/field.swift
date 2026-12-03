import AppKit

final class LineTextField: NSTextField {
  private static let editingActions: [String: Selector] = [
    "x": #selector(NSText.cut(_:)),
    "c": #selector(NSText.copy(_:)),
    "v": #selector(NSText.paste(_:)),
    "a": #selector(NSResponder.selectAll(_:)),
  ]

  override func viewDidMoveToWindow() {
    super.viewDidMoveToWindow()
    window?.makeFirstResponder(self)
    guard let editor = currentEditor() as? NSTextView else { return }
    editor.insertionPointColor = NSColor(ThemeColors.text)
    Self.typeOnlyWhatIsTyped(in: editor)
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

  private static func typeOnlyWhatIsTyped(in editor: NSTextView) {
    editor.isAutomaticSpellingCorrectionEnabled = false
    editor.isContinuousSpellCheckingEnabled = false
    editor.isGrammarCheckingEnabled = false
    editor.isAutomaticTextReplacementEnabled = false
    editor.isAutomaticTextCompletionEnabled = false
    editor.isAutomaticQuoteSubstitutionEnabled = false
    editor.isAutomaticDashSubstitutionEnabled = false
    editor.isAutomaticLinkDetectionEnabled = false
    editor.isAutomaticDataDetectionEnabled = false
    editor.inlinePredictionType = .no
  }
}
