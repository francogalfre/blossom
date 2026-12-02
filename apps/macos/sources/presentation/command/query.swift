import AppKit
import SwiftUI

struct QueryFieldView: NSViewRepresentable {
  let query: String
  let placeholder: String
  let search: (String) -> Void
  let selectNext: () -> Void
  let selectPrevious: () -> Void
  let runSelected: () -> Void
  let close: () -> Void

  @MainActor
  final class Coordinator: NSObject, NSTextFieldDelegate {
    var field: QueryFieldView

    init(field: QueryFieldView) {
      self.field = field
    }

    func controlTextDidChange(_ notification: Notification) {
      guard let textField = notification.object as? NSTextField else { return }
      field.search(textField.stringValue)
    }

    func control(
      _ control: NSControl,
      textView: NSTextView,
      doCommandBy commandSelector: Selector
    ) -> Bool {
      switch commandSelector {
      case #selector(NSResponder.moveDown(_:)): field.selectNext()
      case #selector(NSResponder.moveUp(_:)): field.selectPrevious()
      case #selector(NSResponder.insertNewline(_:)): field.runSelected()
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

  func makeNSView(context: Context) -> QueryTextField {
    let textField = QueryTextField()
    textField.stringValue = query
    textField.delegate = context.coordinator
    textField.isBordered = false
    textField.drawsBackground = false
    textField.focusRingType = .none
    textField.font = ThemeTypography.query
    textField.textColor = NSColor(ThemeColors.text)
    textField.cell?.isScrollable = true
    textField.cell?.wraps = false
    textField.placeholderAttributedString = NSAttributedString(
      string: placeholder,
      attributes: [
        .font: ThemeTypography.query,
        .foregroundColor: NSColor(ThemeColors.textTertiary.resolve(in: context.environment)),
      ]
    )
    textField.setAccessibilityLabel(String(localized: "Search commands"))
    return textField
  }

  func updateNSView(_ textField: QueryTextField, context: Context) {
    context.coordinator.field = self
  }
}
