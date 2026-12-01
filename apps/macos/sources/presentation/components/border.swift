import SwiftUI

struct ChipOutline: ViewModifier {
  let border: Color

  func body(content: Content) -> some View {
    content
      .padding(.vertical, ThemeSpacing.chipVertical)
      .padding(.horizontal, ThemeSpacing.chipHorizontal)
      .overlay(
        RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)
          .strokeBorder(border, lineWidth: ThemeSizes.hairline)
      )
  }
}
