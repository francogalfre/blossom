import SwiftUI

struct ChipView: View {
  private let label: Text
  private let color: Color
  private let border: Color
  private let isWhole: Bool

  init(label: LocalizedStringKey, color: Color, border: Color) {
    self.label = Text(label)
    self.color = color
    self.border = border
    isWhole = true
  }

  init(verbatim label: String, color: Color, border: Color) {
    self.init(clipped: Text(verbatim: label), color: color, border: border)
  }

  init(clipped label: Text, color: Color, border: Color) {
    self.label = label
    self.color = color
    self.border = border
    isWhole = false
  }

  var body: some View {
    label
      .font(ThemeTypography.label)
      .foregroundStyle(color)
      .lineLimit(1)
      .padding(.vertical, ThemeSpacing.chipVertical)
      .padding(.horizontal, ThemeSpacing.chipHorizontal)
      .overlay(
        RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)
          .strokeBorder(border, lineWidth: ThemeSizes.hairline)
      )
      .fixedSize(horizontal: isWhole, vertical: true)
  }
}
