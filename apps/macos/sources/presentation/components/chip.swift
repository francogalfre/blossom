import SwiftUI

struct ChipView: View {
  let label: LocalizedStringKey
  let color: Color
  let border: Color

  var body: some View {
    Text(label)
      .font(ThemeTypography.label)
      .foregroundStyle(color)
      .padding(.vertical, ThemeSpacing.chipVertical)
      .padding(.horizontal, ThemeSpacing.chipHorizontal)
      .overlay(
        RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)
          .strokeBorder(border, lineWidth: ThemeSizes.hairline)
      )
      .fixedSize()
  }
}
