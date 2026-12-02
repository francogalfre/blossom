import AppKit

final class QueryTextField: NSTextField {
  private static let editingActions: [String: Selector] = [
    "x": #selector(NSText.cut(_:)),
    "c": #selector(NSText.copy(_:)),
    "v": #selector(NSText.paste(_:)),
    "a": #selector(NSResponder.selectAll(_:)),
  ]

  var focusesWhenShown = true
  var onFocus: () -> Void = {}

  override func viewDidMoveToWindow() {
    super.viewDidMoveToWindow()
    if focusesWhenShown {
      window?.makeFirstResponder(self)
    }
  }

  override func becomeFirstResponder() -> Bool {
    let becomes = super.becomeFirstResponder()
    if becomes, let editor = currentEditor() as? NSTextView {
      editor.insertionPointColor = NSColor(ThemeColors.text)
      Self.typeOnlyWhatIsTyped(in: editor)
      onFocus()
    }
    return becomes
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
