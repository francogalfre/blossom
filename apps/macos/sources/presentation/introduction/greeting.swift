import Bridge
import SwiftUI

struct IntroductionGreetingView: View {
  let accent: Accent

  var body: some View {
    HStack(alignment: .top, spacing: ThemeSpacing.headerItem) {
      MarkShape()
        .fill(ThemeAccents.color(of: accent))
        .frame(width: ThemeSizes.introductionMark, height: ThemeSizes.introductionMark)
        .accessibilityHidden(true)
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        Text(verbatim: IntroductionView.heading(of: .welcome))
          .font(ThemeTypography.welcomeTitle)
          .foregroundStyle(ThemeColors.text)
          .accessibilityAddTraits(.isHeader)
        Group {
          Text("Your coding agents show up next to the notch.")
          Text("When one of them needs you, a panel opens here.")
          Text("Blossom never takes the keyboard by itself.")
        }
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      }
    }
  }
}
