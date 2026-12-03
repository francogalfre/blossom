import AppKit
import SwiftUI

struct LineFieldView: NSViewRepresentable {
  let text: String
  let placeholder: String
  let label: String
  let font: NSFont
  var isFocusedWhenShown = true
  let change: (String) -> Void
  let selectNext: () -> Void
  let selectPrevious: () -> Void
  let submit: () -> Void
  let close: () -> Void

  @MainActor
  final class Coordinator: NSObject, NSTextFieldDelegate {
    var field: LineFieldView

    init(field: LineFieldView) {
      self.field = field
    }

    func controlTextDidChange(_ notification: Notification) {
      guard let textField = notification.object as? NSTextField else { return }
      field.change(textField.stringValue)
    }

    func control(
      _ control: NSControl,
      textView: NSTextView,
      doCommandBy commandSelector: Selector
    ) -> Bool {
      switch commandSelector {
      case #selector(NSResponder.moveDown(_:)): field.selectNext()
      case #selector(NSResponder.moveUp(_:)): field.selectPrevious()
      case #selector(NSResponder.insertNewline(_:)): field.submit()
      case #selector(NSResponder.cancelOperation(_:)): field.close()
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

  func makeNSView(context: Context) -> LineTextField {
    let textField = LineTextField()
    textField.isFocusedWhenShown = isFocusedWhenShown
    textField.stringValue = text
    textField.delegate = context.coordinator
    textField.isBordered = false
    textField.drawsBackground = false
    textField.focusRingType = .none
    textField.font = font
    textField.textColor = NSColor(ThemeColors.text)
    textField.cell?.isScrollable = true
    textField.cell?.wraps = false
    textField.placeholderAttributedString = placeholderText(in: context.environment)
    textField.setAccessibilityLabel(label)
    return textField
  }

  func updateNSView(_ textField: LineTextField, context: Context) {
    context.coordinator.field = self
    textField.placeholderAttributedString = placeholderText(in: context.environment)
  }

  private func placeholderText(in environment: EnvironmentValues) -> NSAttributedString {
    NSAttributedString(
      string: placeholder,
      attributes: [
        .font: font,
        .foregroundColor: NSColor(ThemeColors.textTertiary.resolve(in: environment)),
      ]
    )
  }
}
