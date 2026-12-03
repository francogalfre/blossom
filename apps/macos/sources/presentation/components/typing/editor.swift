import AppKit
import Carbon.HIToolbox

final class LinesTextView: NSTextView {
  var submit: () -> Void = {}
  var interrupt: () -> Void = {}
  var stop: () -> Void = {}
  var close: () -> Void = {}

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
      submit()
    case .shift where isReturn:
      insertNewline(nil)
    case .command where isReturn:
      interrupt()
    case .command where Int(event.keyCode) == kVK_ANSI_Period:
      stop()
    case _ where Int(event.keyCode) == kVK_Escape:
      close()
    default:
      guard let action = TypedText.editingAction(of: event) else { return false }
      return NSApp.sendAction(action, to: self, from: self)
    }
    return true
  }
}
