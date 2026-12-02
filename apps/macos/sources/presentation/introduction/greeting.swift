import Bridge
import SwiftUI

struct IntroductionGreetingView: View {
  let accent: Accent
  let proceed: (_ isChosenWithVoiceOver: Bool) -> Void

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.introductionBlock) {
      MarkShape()
        .fill(ThemeAccents.color(of: accent))
        .frame(width: ThemeSizes.introductionMark, height: ThemeSizes.introductionMark)
        .accessibilityHidden(true)
      VStack(alignment: .leading, spacing: ThemeSpacing.introductionLine) {
        Text("Blossom lives up here")
          .font(ThemeTypography.welcomeTitle)
          .foregroundStyle(ThemeColors.text)
          .accessibilityAddTraits(.isHeader)
        Text(
          "While an agent works, you will see it next to the notch. When one needs you, it says so. The rest of the time this is just your notch."
        )
        .font(ThemeTypography.body)
        .lineSpacing(ThemeSpacing.introductionLeading)
        .foregroundStyle(ThemeColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      }
      IntroductionButtonView(
        title: "Find my agents",
        height: ThemeSizes.requestControl,
        edge: ThemeSpacing.introductionButtonEdge,
        action: proceed
      )
    }
    .padding(.top, ThemeSpacing.introductionTop)
    .padding(.horizontal, ThemeSpacing.introductionEdge)
    .padding(.bottom, ThemeSpacing.introductionEdge)
  }
}
