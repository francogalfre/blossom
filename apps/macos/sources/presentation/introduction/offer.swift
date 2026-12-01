import SwiftUI

struct IntroductionOfferView: View {
  let opensAtLogin: Bool
  let change: () -> Void

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        Text(verbatim: IntroductionView.heading(of: .login))
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.text)
          .accessibilityAddTraits(.isHeader)
        Text(
          "Blossom starts with your Mac only if you turn this on. You can change it in Settings."
        )
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      }
      MenuEntryView(label: "Open Blossom at login", accent: nil, choose: change) {
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          if opensAtLogin {
            Image(systemName: ThemeSymbols.check)
              .font(ThemeTypography.label)
              .foregroundStyle(ThemeColors.text)
              .accessibilityHidden(true)
          }
          KeycapView(key: "O", isOnPrimary: false)
        }
      }
      .keyboardShortcut("o", modifiers: [])
      .accessibilityValue(opensAtLogin ? Text("On") : Text("Off"))
    }
  }
}
