import SwiftUI

struct KeycapView: View {
  let key: LocalizedStringKey
  let isOnPrimary: Bool

  var body: some View {
    Text(key)
      .font(ThemeTypography.caption)
      .foregroundStyle(isOnPrimary ? ThemeColors.onPrimary : ThemeColors.textSecondary)
      .padding(.horizontal, ThemeSpacing.keycapHorizontal)
      .frame(height: ThemeSizes.keycap)
      .overlay(
        RoundedRectangle(cornerRadius: ThemeRadii.keycap, style: .continuous)
          .strokeBorder(
            isOnPrimary ? ThemeColors.keycapBorderOnPrimary : ThemeColors.keycapBorder,
            lineWidth: ThemeSizes.hairline
          )
      )
      .fixedSize()
      .accessibilityHidden(true)
  }
}
