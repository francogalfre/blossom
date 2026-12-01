import SwiftUI

struct CodeBlock: ViewModifier {
  func body(content: Content) -> some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.code, style: .continuous)

    content
      .background(ThemeColors.raised, in: shape)
      .overlay(shape.strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline))
  }
}
