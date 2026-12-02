import Bridge
import SwiftUI

struct QuestionOptionButton: View {
  let option: QuestionOption
  let answer: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: answer) {
      HStack(spacing: ThemeSpacing.controlItem) {
        Text(verbatim: option.name)
          .font(ThemeTypography.button)
          .lineLimit(ThemeSizes.questionOptionLineLimit)
          .multilineTextAlignment(.leading)
        Spacer(minLength: 0)
        if let key = option.key {
          KeycapView(key: AnswerLegend.label(of: key), isOnPrimary: false)
        }
      }
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .padding(.vertical, ThemeSpacing.optionVertical)
      .frame(minHeight: ThemeSizes.requestControl)
      .foregroundStyle(ThemeColors.text)
      .background(ThemeColors.raised, in: shape)
      .overlay(shape.strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline))
      .contentShape(shape)
    }
    .buttonStyle(.pressing)
    .accessibilityHint(AnswerLegend.hint(of: option.key))
  }
}
