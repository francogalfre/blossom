import SwiftUI

struct SettingsContainer: ViewModifier {
  func body(content: Content) -> some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.container, style: .continuous)

    content
      .background(ThemeWindowColors.container, in: shape)
      .overlay(shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline))
  }
}
