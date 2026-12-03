import AppKit
import Carbon.HIToolbox

final class LinesTextView: NSTextView {
  var pressReturn: (() -> Void)?
  var pressCommandReturn: () -> Void = {}
  var pressCommandPeriod: (() -> Void)?
  var pressEscape: () -> Void = {}

  override func viewDidMoveToWindow() {
    super.viewDidMoveToWindow()
    window?.makeFirstResponder(self)
  }

  override func performKeyEquivalent(with event: NSEvent) -> Bool {
    guard window?.firstResponder === self, answers(event) else {
      return super.performKeyEquivalent(with: event)
    }
    return true
  }

  override func keyDown(with event: NSEvent) {
    if !answers(event) {
      super.keyDown(with: event)
    }
  }

  private func answers(_ event: NSEvent) -> Bool {
    guard event.type == .keyDown, !hasMarkedText() else { return false }
    let modifiers = event.modifierFlags.intersection([.command, .control, .option, .shift])
    let isReturn = [kVK_Return, kVK_ANSI_KeypadEnter].contains(Int(event.keyCode))
    switch modifiers {
    case [] where isReturn:
      if let pressReturn {
        pressReturn()
      } else {
        insertNewline(nil)
      }
    case .shift where isReturn:
      insertNewline(nil)
    case .command where isReturn:
      pressCommandReturn()
    case .command where Int(event.keyCode) == kVK_ANSI_Period && pressCommandPeriod != nil:
      pressCommandPeriod?()
    case _ where Int(event.keyCode) == kVK_Escape:
      pressEscape()
    default:
      guard let action = TypedText.editingAction(of: event) else { return false }
      return NSApp.sendAction(action, to: self, from: self)
    }
    return true
  }
}
