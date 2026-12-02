import AppKit
import SwiftUI

struct WritingFieldView: NSViewRepresentable {
  let placeholder: String
  let label: String
  let isFocused: Bool
  let focused: () -> Void
  let left: () -> Void
  let cancelled: () -> Void
  let submit: (String) -> Void

  @MainActor
  final class Coordinator: NSObject, NSTextFieldDelegate {
    var field: WritingFieldView

    init(field: WritingFieldView) {
      self.field = field
    }

    func controlTextDidEndEditing(_ notification: Notification) {
      field.left()
    }

    func control(
      _ control: NSControl,
      textView: NSTextView,
      doCommandBy commandSelector: Selector
    ) -> Bool {
      switch commandSelector {
      case #selector(NSResponder.insertNewline(_:)):
        field.submit(control.stringValue)
      case #selector(NSResponder.cancelOperation(_:)):
        control.window?.makeFirstResponder(nil)
        field.cancelled()
      case #selector(NSResponder.insertTab(_:)),
        #selector(NSResponder.insertBacktab(_:)),
        #selector(NSResponder.insertTabIgnoringFieldEditor(_:)),
        #selector(NSResponder.insertNewlineIgnoringFieldEditor(_:)):
        break
      default: return false
      }
      return true
    }
  }

  func makeCoordinator() -> Coordinator {
    Coordinator(field: self)
  }

  func makeNSView(context: Context) -> QueryTextField {
    let textField = QueryTextField()
    textField.focusesWhenShown = isFocused
    textField.onFocus = { [weak coordinator = context.coordinator] in
      coordinator?.field.focused()
    }
    textField.delegate = context.coordinator
    textField.isBordered = false
    textField.drawsBackground = false
    textField.focusRingType = .none
    textField.font = ThemeTypography.typing
    textField.textColor = NSColor(ThemeColors.text)
    textField.cell?.isScrollable = true
    textField.cell?.wraps = false
    textField.isAutomaticTextCompletionEnabled = false
    textField.placeholderAttributedString = NSAttributedString(
      string: placeholder,
      attributes: [
        .font: ThemeTypography.typing,
        .foregroundColor: NSColor(ThemeColors.textTertiary.resolve(in: context.environment)),
      ]
    )
    textField.setAccessibilityLabel(label)
    return textField
  }

  func updateNSView(_ textField: QueryTextField, context: Context) {
    context.coordinator.field = self
    guard isFocused, textField.currentEditor() == nil, let window = textField.window else { return }
    Task { @MainActor in
      window.makeFirstResponder(textField)
    }
  }
}
