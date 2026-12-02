import Bridge
import SwiftUI

struct TypingRowView: View {
  let placeholder: String
  let label: String
  let key: AnswerKey?
  let isTyping: Bool
  let isRefused: Bool
  let accent: Accent
  let start: () -> Void
  let change: (String) -> Void
  let submit: () -> Void
  let leave: () -> Void

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
      if isTyping {
        row {
          LineFieldView(
            text: "",
            placeholder: placeholder,
            label: label,
            font: ThemeTypography.typing,
            change: change,
            selectNext: {},
            selectPrevious: {},
            submit: submit,
            close: leave
          )
          KeycapView(key: "↩", isOnPrimary: false)
        }
      } else {
        Button(action: start) {
          row {
            Text(verbatim: placeholder)
              .font(ThemeTypography.body)
              .foregroundStyle(ThemeColors.textTertiary)
            Spacer(minLength: 0)
            if let key {
              KeycapView(key: AnswerLegend.label(of: key), isOnPrimary: false)
            }
          }
          .contentShape(Rectangle())
        }
        .buttonStyle(.pressing)
        .accessibilityLabel(label)
        .accessibilityHint(AnswerLegend.hint(of: key))
      }
      if isRefused {
        Text("Not sent: write something, 8 KiB at most.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
  }

  private func row(@ViewBuilder content: () -> some View) -> some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    return HStack(spacing: ThemeSpacing.controlItem) {
      Image(systemName: ThemeSymbols.note)
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      content()
    }
    .padding(.horizontal, ThemeSpacing.controlEdge)
    .frame(height: ThemeSizes.requestControl)
    .background(ThemeColors.raised, in: shape)
    .overlay(
      shape.strokeBorder(
        isTyping
          ? AnyShapeStyle(ThemeAccents.color(of: accent)) : AnyShapeStyle(ThemeColors.hairline),
        lineWidth: isTyping ? ThemeSizes.focusRing : ThemeSizes.hairline
      )
    )
  }
}
