import SwiftUI

struct QuestionPositionView: View {
  let step: Int
  let count: Int
  let goBack: () -> Void

  var body: some View {
    HStack(spacing: ThemeSpacing.keycapMeaning) {
      if step > 0 {
        Button(action: goBack) {
          Image(systemName: ThemeSymbols.previousQuestion)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text("Previous question"))
      }
      Text("Question \(step + 1) of \(count)")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textTertiary)
      Spacer(minLength: 0)
      if step > 0 {
        KeycapView(key: "←", isOnPrimary: false)
      }
    }
  }
}
