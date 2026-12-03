import Bridge
import SwiftUI

struct InboxChoiceButton: View {
  let name: String
  let key: AnswerKey?
  let isPrimary: Bool
  let answer: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: answer) {
      HStack(spacing: ThemeSpacing.controlItem) {
        Text(verbatim: name)
          .font(ThemeTypography.button)
          .lineLimit(1)
        Spacer(minLength: 0)
        if let key {
          KeycapView(key: AnswerLegend.label(of: key), isOnPrimary: isPrimary)
        }
      }
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(maxWidth: .infinity)
      .frame(height: ThemeSizes.control)
      .foregroundStyle(isPrimary ? ThemeColors.onPrimary : ThemeColors.text)
      .background(isPrimary ? ThemeColors.primaryFill : ThemeColors.notch, in: shape)
      .overlay(
        shape.strokeBorder(
          isPrimary ? AnyShapeStyle(ThemeColors.primaryFill) : AnyShapeStyle(ThemeColors.hairline),
          lineWidth: ThemeSizes.hairline
        )
      )
      .contentShape(shape)
    }
    .buttonStyle(.pressing)
    .accessibilityHint(AnswerLegend.hint(of: key))
  }
}
