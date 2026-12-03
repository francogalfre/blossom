import AppKit
import SwiftUI

struct LinesFieldView: NSViewRepresentable {
  let text: String
  var version = 0
  let label: String
  let change: (String) -> Void
  let pressReturn: (() -> Void)?
  let pressCommandReturn: () -> Void
  let pressCommandPeriod: (() -> Void)?
  let pressEscape: () -> Void

  @MainActor
  final class Coordinator: NSObject, NSTextViewDelegate {
    var field: LinesFieldView
    var appliedVersion: Int

    init(field: LinesFieldView) {
      self.field = field
      appliedVersion = field.version
    }

    func textDidChange(_ notification: Notification) {
      guard let textView = notification.object as? NSTextView else { return }
      field.change(textView.string)
    }
  }

  func makeCoordinator() -> Coordinator {
    Coordinator(field: self)
  }

  func makeNSView(context: Context) -> NSScrollView {
    let textView = LinesTextView(frame: .zero)
    textView.string = text
    textView.delegate = context.coordinator
    textView.isRichText = false
    textView.allowsUndo = true
    textView.drawsBackground = false
    textView.font = ThemeTypography.typing
    textView.textColor = NSColor(ThemeColors.text)
    textView.insertionPointColor = NSColor(ThemeColors.text)
    textView.textContainerInset = ThemeSpacing.fieldInset
    textView.isVerticallyResizable = true
    textView.isHorizontallyResizable = false
    textView.autoresizingMask = [.width]
    textView.maxSize = CGSize(
      width: CGFloat.greatestFiniteMagnitude, height: .greatestFiniteMagnitude)
    textView.textContainer?.widthTracksTextView = true
    textView.setAccessibilityLabel(label)
    TypedText.typeOnlyWhatIsTyped(in: textView)
    connect(textView)
    let scrollView = NSScrollView()
    scrollView.documentView = textView
    scrollView.drawsBackground = false
    scrollView.hasVerticalScroller = true
    scrollView.autohidesScrollers = true
    scrollView.scrollerStyle = .overlay
    return scrollView
  }

  func updateNSView(_ scrollView: NSScrollView, context: Context) {
    context.coordinator.field = self
    guard let textView = scrollView.documentView as? LinesTextView else { return }
    connect(textView)
    guard context.coordinator.appliedVersion != version, !textView.hasMarkedText() else { return }
    context.coordinator.appliedVersion = version
    textView.string = text
    textView.setSelectedRange(NSRange(location: (text as NSString).length, length: 0))
    textView.window?.makeFirstResponder(textView)
  }

  private func connect(_ textView: LinesTextView) {
    textView.pressReturn = pressReturn
    textView.pressCommandReturn = pressCommandReturn
    textView.pressCommandPeriod = pressCommandPeriod
    textView.pressEscape = pressEscape
  }
}
