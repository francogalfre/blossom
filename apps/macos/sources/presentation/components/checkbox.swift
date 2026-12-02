import SwiftUI

struct CheckboxView: View {
  let isChecked: Bool
  let accent: Color

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.checkbox, style: .continuous)

    ZStack {
      if isChecked {
        shape.fill(accent)
        Image(systemName: ThemeSymbols.check)
          .font(ThemeTypography.checkboxMark)
          .foregroundStyle(ThemeColors.onAccent)
      } else {
        shape.strokeBorder(ThemeColors.checkboxBorder, lineWidth: ThemeSizes.checkboxBorder)
      }
    }
    .frame(width: ThemeSizes.checkbox, height: ThemeSizes.checkbox)
    .accessibilityHidden(true)
  }
}
