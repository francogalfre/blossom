import SwiftUI

struct SettingsKeycapView: View {
  let key: Text

  var body: some View {
    key
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeWindowColors.textSecondary)
      .padding(.horizontal, ThemeSpacing.keycapHorizontal)
      .frame(height: ThemeSizes.keycap)
      .overlay(
        RoundedRectangle(cornerRadius: ThemeRadii.keycap, style: .continuous)
          .strokeBorder(ThemeWindowColors.keycapBorder, lineWidth: ThemeSizes.hairline)
      )
      .fixedSize()
  }
}
