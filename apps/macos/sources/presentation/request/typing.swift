import Bridge
import SwiftUI

struct TypingRowView: View {
  let placeholder: String
  let label: String
  let key: AnswerKey?
  let isFocused: Bool
  let isRefused: Bool
  let accent: Accent
  let focused: () -> Void
  let left: () -> Void
  let cancelled: () -> Void
  let submit: (String) -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
      HStack(spacing: ThemeSpacing.controlItem) {
        Image(systemName: ThemeSymbols.note)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .accessibilityHidden(true)
        WritingFieldView(
          placeholder: placeholder,
          label: label,
          isFocused: isFocused,
          focused: focused,
          left: left,
          cancelled: cancelled,
          submit: submit
        )
        if isFocused {
          KeycapView(key: "↩", isOnPrimary: false)
        } else if let key {
          KeycapView(key: AnswerLegend.label(of: key), isOnPrimary: false)
        }
      }
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(height: ThemeSizes.requestControl)
      .background(ThemeColors.raised, in: shape)
      .overlay(
        shape.strokeBorder(
          isFocused
            ? AnyShapeStyle(ThemeAccents.color(of: accent)) : AnyShapeStyle(ThemeColors.hairline),
          lineWidth: isFocused ? ThemeSizes.focusRing : ThemeSizes.hairline
        )
      )
      if isRefused {
        Text("Not sent: write something, 8 KiB at most.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
  }
}
