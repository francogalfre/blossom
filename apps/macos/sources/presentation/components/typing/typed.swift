import AppKit

@MainActor
enum TypedText {
  private static let editingActions: [String: Selector] = [
    "x": #selector(NSText.cut(_:)),
    "c": #selector(NSText.copy(_:)),
    "v": #selector(NSText.paste(_:)),
    "a": #selector(NSResponder.selectAll(_:)),
  ]

  static func editingAction(of event: NSEvent) -> Selector? {
    let modifiers = event.modifierFlags.intersection([.command, .control, .option, .shift])
    guard modifiers == .command, let key = event.charactersIgnoringModifiers?.lowercased() else {
      return nil
    }
    return editingActions[key]
  }

  static func typeOnlyWhatIsTyped(in editor: NSTextView) {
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
