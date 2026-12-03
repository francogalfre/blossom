import Bridge
import SwiftUI

struct ChangedLineView: View {
  let line: ChangedLine

  var body: some View {
    Group {
      switch line {
      case .folded(let count):
        Text("\(Int(count)) unchanged lines")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textTertiary)
          .padding(.vertical, ThemeSpacing.changedLine)
      case .kept(let text):
        signed(" ", text, color: ThemeColors.textSecondary)
      case .added(let text):
        signed("+", text, color: ThemeColors.addedLine)
      case .removed(let text):
        signed("\u{2212}", text, color: ThemeColors.removedLine)
      }
    }
    .padding(.horizontal, ThemeSpacing.codeHorizontal)
    .frame(maxWidth: .infinity, alignment: .leading)
    .background(fill)
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Self.spoken(line))
  }

  static func spoken(_ line: ChangedLine) -> String {
    switch line {
    case .folded(let count): String(localized: "\(Int(count)) unchanged lines")
    case .kept(let text): String(localized: "Unchanged: \(text)")
    case .added(let text): String(localized: "Added: \(text)")
    case .removed(let text): String(localized: "Removed: \(text)")
    }
  }

  private var fill: Color {
    switch line {
    case .added: ThemeColors.addedLineFill
    case .removed: ThemeColors.removedLineFill
    case .kept, .folded: .clear
    }
  }

  private func signed(_ sign: String, _ text: String, color: Color) -> some View {
    HStack(alignment: .firstTextBaseline, spacing: ThemeSpacing.planMarker) {
      Text(verbatim: sign)
      Text(verbatim: text)
        .fixedSize(horizontal: false, vertical: true)
    }
    .font(ThemeTypography.code)
    .foregroundStyle(color)
  }
}
